"""Version Android : construit dist/A-Survivor-to-the-Past-android.apk.

Le jeu (crates/game/src/main.rs) est compile en bibliotheque pour NativeActivity (crates/android) pour les telephones (arm64-v8a) et les emulateurs / Chromebook (x86_64). Les fichiers du jeu sont
dans assets/game.pak (meme format que la version web, musiques comprises), extraits au premier lancement.
Seul code Java : research/tools/android/MainActivity.java (NativeActivity en plein ecran immersif, barres du
systeme cachees ; un glissement depuis le bas les montre).

Necessite : SDK Android (ANDROID_HOME, build-tools, plateforme), NDK, JDK (javac, keytool, apksigner), cibles Rust
aarch64-linux-android et x86_64-linux-android.

Signature : cle de publication hors du depot (ANDROID_KEYSTORE, par defaut ~/.astp-android/release.jks),
creee au premier passage ; son mot de passe est dans le fichier voisin release.pass. Il faut la garder
(sauvegarde) : une mise a jour de l'APK doit etre signee avec la meme cle.

  python research/tools/make_apk.py            # compile, empaquette, signe
  python research/tools/make_apk.py --abi x86_64 --no-build
"""
import argparse
import hashlib
import os
import re
import secrets
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "research" / "tools"))
import make_web  # noqa: E402  (liste des fichiers du paquet)

VERSION = re.search(r'version\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8")).group(1)
CRATE = ROOT / "crates" / "android"
PACKAGE = "com.asurvivortothepast.game"
MIN_SDK, TARGET_SDK = 26, 35
ABIS = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}
SDK = Path(os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or Path.home() / "AppData" / "Local" / "Android" / "Sdk")
KEYSTORE = Path(os.environ.get("ANDROID_KEYSTORE") or Path.home() / ".astp-android" / "release.jks")
EXE = ".exe" if os.name == "nt" else ""
CMD = ".cmd" if os.name == "nt" else ""
BAT = ".bat" if os.name == "nt" else ""

MANIFEST = """<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{package}" android:versionCode="{code}" android:versionName="{version}">
    <uses-permission android:name="android.permission.INTERNET" />
    <uses-feature android:glEsVersion="0x00030000" android:required="true" />
    <uses-feature android:name="android.hardware.touchscreen" android:required="false" />
    <uses-feature android:name="android.hardware.gamepad" android:required="false" />
    <application android:label="A Survivor to the Past" android:icon="@mipmap/ic_launcher"
        android:hasCode="true" android:extractNativeLibs="true" android:isGame="true"
        android:appCategory="game" android:allowBackup="true"
        android:theme="@android:style/Theme.Black.NoTitleBar.Fullscreen">
        <activity android:name="{package}.MainActivity" android:exported="true"
            android:screenOrientation="sensorLandscape" android:launchMode="singleTask"
            android:configChanges="mcc|mnc|locale|touchscreen|keyboard|keyboardHidden|navigation|orientation|screenLayout|uiMode|screenSize|smallestScreenSize|density|layoutDirection|fontScale|colorMode|fontWeightAdjustment|grammaticalGender">
            <meta-data android:name="android.app.lib_name" android:value="astp" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
"""

ICONS = {"mdpi": 48, "hdpi": 72, "xhdpi": 96, "xxhdpi": 144, "xxxhdpi": 192}
# Android 8+ : icone adaptative (108 dp, pleine) ; sans elle le lanceur pose l'icone aux coins
# transparents sur un disque blanc
ADAPTIVE = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@android:color/black" />
    <foreground android:drawable="@mipmap/ic_launcher_fg" />
</adaptive-icon>
"""


def latest(d: Path) -> Path:
    return sorted((p for p in d.iterdir() if p.is_dir()), key=lambda p: [int(x) if x.isdigit() else 0 for x in re.split(r"[.-]", p.name)])[-1]


def version_code(v):
    a, b, c = (int(x) for x in v.split(".")[:3])
    return a * 10000 + b * 100 + c


# Croix des manettes : Android l'envoie en axes HAT, que winit jette (il ne lit que AXIS_X / AXIS_Y). Ce
# bout de code, ajoute a une copie de winit (dist/android-winit, hors du depot) a chaque construction,
# en fait des appuis de touches aux codes Android DPAD (19 a 22), lus par crates/engine (native_pad_key) ;
# 1.3.1 : le stick droit (axes Z / RZ, jetes aussi) part en doigt d'identifiant u64::MAX (native_right_stick).
WINIT_ANCHOR = """                let device_id = event::DeviceId(DeviceId(motion_event.device_id()));
"""
WINIT_HAT = """
                // A Survivor to the Past (research/tools/make_apk.py) : croix d'une manette (axes HAT)
                if motion_event.source() == android_activity::input::Source::Joystick {
                    use android_activity::input::Axis;
                    use std::sync::atomic::{AtomicI32, Ordering};
                    // (x + 1) * 3 + (y + 1) : 4 = croix relachee
                    static HAT: AtomicI32 = AtomicI32::new(4);
                    let p = motion_event.pointer_at_index(0);
                    let dir = |a: Axis| {
                        let v = p.axis_value(a);
                        if v > 0.5 { 1 } else if v < -0.5 { -1 } else { 0 }
                    };
                    let (x, y) = (dir(Axis::HatX), dir(Axis::HatY));
                    let before = HAT.swap((x + 1) * 3 + (y + 1), Ordering::Relaxed);
                    let (bx, by) = (before / 3 - 1, before % 3 - 1);
                    for (code, was, is) in [(19u32, by < 0, y < 0), (20, by > 0, y > 0), (21, bx < 0, x < 0), (22, bx > 0, x > 0)] {
                        if was == is {
                            continue;
                        }
                        let event = event::Event::WindowEvent {
                            window_id,
                            event: event::WindowEvent::KeyboardInput {
                                device_id,
                                event: event::KeyEvent {
                                    state: if is { event::ElementState::Pressed } else { event::ElementState::Released },
                                    physical_key: crate::keyboard::PhysicalKey::Unidentified(crate::keyboard::NativeKeyCode::Android(code)),
                                    logical_key: crate::keyboard::Key::Unidentified(crate::keyboard::NativeKey::Android(code)),
                                    location: crate::keyboard::KeyLocation::Standard,
                                    repeat: false,
                                    text: None,
                                    platform_specific: KeyEventExtra {},
                                },
                                is_synthetic: false,
                            },
                        };
                        callback(event, self.window_target());
                    }
                    // stick droit (axes Z / RZ) : doigt d'identifiant u64::MAX, lu par crates/engine (1.3.1)
                    let event = event::Event::WindowEvent {
                        window_id,
                        event: event::WindowEvent::Touch(event::Touch {
                            device_id,
                            phase: event::TouchPhase::Moved,
                            location: PhysicalPosition { x: p.axis_value(Axis::Z) as f64, y: p.axis_value(Axis::Rz) as f64 },
                            id: u64::MAX,
                            force: None,
                        }),
                    };
                    callback(event, self.window_target());
                }
"""


def patched_winit(env):
    """Copie de winit (version de crates/android/Cargo.lock) avec la lecture de la croix ; chemin a donner a cargo."""
    lock = (CRATE / "Cargo.lock").read_text(encoding="utf-8")
    ver = re.search(r'name = "winit"\nversion = "([^"]+)"', lock).group(1)
    subprocess.run(["cargo", "fetch"], cwd=CRATE, env=env, check=True)
    home = Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo")
    src = next((home / "registry" / "src").glob(f"*/winit-{ver}"))
    out = ROOT / "dist" / "android-winit" / f"winit-{ver}"
    if out.exists():
        shutil.rmtree(out)
    shutil.copytree(src, out)
    f = out / "src" / "platform_impl" / "android" / "mod.rs"
    t = f.read_text(encoding="utf-8")
    if t.count(WINIT_ANCHOR) != 1:
        sys.exit(f"winit {ver} : point d'insertion de la croix introuvable (adapter WINIT_ANCHOR dans make_apk.py)")
    f.write_text(t.replace(WINIT_ANCHOR, WINIT_ANCHOR + WINIT_HAT), encoding="utf-8")
    return out


def build(abis):
    ndk = Path(os.environ.get("ANDROID_NDK_HOME") or latest(SDK / "ndk"))
    bin_dir = next((ndk / "toolchains" / "llvm" / "prebuilt").iterdir()) / "bin"
    env = dict(os.environ, ANDROID_NDK_HOME=str(ndk), ANDROID_NDK_ROOT=str(ndk))
    for abi in abis:
        t = ABIS[abi]
        clang = str(bin_dir / f"{t}{MIN_SDK}-clang{CMD}")
        u = t.replace("-", "_")
        env[f"CARGO_TARGET_{u.upper()}_LINKER"] = clang
        env[f"CC_{u}"] = clang
        env[f"AR_{u}"] = str(bin_dir / f"llvm-ar{EXE}")
    winit = patched_winit(env).as_posix()
    # le patch reecrit l'entree winit de Cargo.lock : remise a l'identique apres la construction (lu apres
    # le `cargo fetch` de patched_winit, qui y a deja reporte un changement de version du jeu)
    lock = (CRATE / "Cargo.lock").read_bytes()
    try:
        for abi in abis:
            t = ABIS[abi]
            subprocess.run(["cargo", "build", "--release", "--target", t, "--config", f'patch.crates-io.winit.path="{winit}"'],
                           cwd=CRATE, env=env, check=True)
    finally:
        (CRATE / "Cargo.lock").write_bytes(lock)


def key():
    """Cle de publication : creee au premier passage (mot de passe aleatoire dans release.pass)."""
    pw = KEYSTORE.with_suffix(".pass")
    if not KEYSTORE.is_file():
        KEYSTORE.parent.mkdir(parents=True, exist_ok=True)
        pw.write_text(secrets.token_urlsafe(24), encoding="utf-8")
        subprocess.run(["keytool", "-genkeypair", "-keystore", str(KEYSTORE), "-alias", "astp", "-keyalg", "RSA",
                        "-keysize", "4096", "-validity", "36500", "-storepass:file", str(pw), "-keypass:file", str(pw),
                        "-dname", "CN=A Survivor to the Past"], check=True)
        print(f"nouvelle cle de publication : {KEYSTORE} (a sauvegarder avec {pw.name})")
    return pw


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--abi", action="append", choices=list(ABIS), help="architecture (repetable ; defaut : toutes)")
    a = ap.parse_args()
    abis = a.abi or list(ABIS)
    crate_version = re.search(r'^version\s*=\s*"([^"]+)"', (CRATE / "Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
    if crate_version != VERSION:
        sys.exit(f"crates/android/Cargo.toml : version {crate_version}, l'espace de travail est en {VERSION}")
    if not a.no_build:
        build(abis)
    tools = latest(SDK / "build-tools")
    platform = SDK / "platforms" / f"android-{TARGET_SDK}" / "android.jar"
    work = ROOT / "dist" / "android"
    if work.exists():
        shutil.rmtree(work)
    res = work / "res"
    from PIL import Image
    icon = Image.open(ROOT / "assets/icons/icon_512.png").convert("RGBA")
    fg = Image.open(ROOT / "assets/icons/icon_adaptive_432.png").convert("RGBA")
    for dpi, px in ICONS.items():
        d = res / f"mipmap-{dpi}"
        d.mkdir(parents=True)
        icon.resize((px, px), Image.LANCZOS).save(d / "ic_launcher.png")
        fg.resize((px * 9 // 4, px * 9 // 4), Image.LANCZOS).save(d / "ic_launcher_fg.png")
    (res / "mipmap-anydpi-v26").mkdir()
    (res / "mipmap-anydpi-v26" / "ic_launcher.xml").write_text(ADAPTIVE, encoding="utf-8")
    (work / "AndroidManifest.xml").write_text(
        MANIFEST.format(package=PACKAGE, code=version_code(VERSION), version=VERSION), encoding="utf-8")
    flat = work / "res.zip"
    subprocess.run([str(tools / f"aapt2{EXE}"), "compile", "--dir", str(res), "-o", str(flat)], check=True)
    base = work / "base.apk"
    subprocess.run([str(tools / f"aapt2{EXE}"), "link", "-o", str(base), "-I", str(platform),
                    "--manifest", str(work / "AndroidManifest.xml"), "--min-sdk-version", str(MIN_SDK),
                    "--target-sdk-version", str(TARGET_SDK), str(flat)], check=True)
    # MainActivity.java -> classes.dex
    classes = work / "classes"
    subprocess.run(["javac", "--release", "8", "-Xlint:-options", "-classpath", str(platform), "-d", str(classes),
                    str(ROOT / "research/tools/android/MainActivity.java")], check=True)
    subprocess.run([str(tools / f"d8{BAT}"), "--release", "--min-api", str(MIN_SDK), "--lib", str(platform),
                    "--output", str(work), *map(str, classes.rglob("*.class"))], check=True)
    # fichiers du jeu (comme la version web) + musiques utilisees
    files = make_web.pak_files() + [f"assets/audio/music/{m}" for m in make_web.music_files()]
    pak = work / "game.pak"
    size = make_web.write_pak(files, pak)
    unsigned = work / "unsigned.apk"
    shutil.copy(base, unsigned)
    with zipfile.ZipFile(unsigned, "a") as z:
        z.write(pak, "assets/game.pak", compress_type=zipfile.ZIP_STORED)
        # empreinte du paquet : le jeu reinstalle ses fichiers quand elle change, meme sans nouveau numero de version
        z.writestr("assets/game.pak.id", hashlib.sha256(pak.read_bytes()).hexdigest())
        z.write(work / "classes.dex", "classes.dex", compress_type=zipfile.ZIP_DEFLATED)
        for abi in abis:
            so = CRATE / "target" / ABIS[abi] / "release" / "libastp.so"
            if not so.is_file():
                sys.exit(f"bibliotheque absente : {so}")
            z.write(so, f"lib/{abi}/libastp.so", compress_type=zipfile.ZIP_DEFLATED)
    aligned = work / "aligned.apk"
    subprocess.run([str(tools / f"zipalign{EXE}"), "-f", "-p", "4", str(unsigned), str(aligned)], check=True)
    pw = key()
    out = ROOT / "dist" / "A-Survivor-to-the-Past-android.apk"
    subprocess.run([str(tools / f"apksigner{BAT}"), "sign", "--ks", str(KEYSTORE), "--ks-key-alias", "astp",
                    "--ks-pass", f"file:{pw}", "--out", str(out), str(aligned)], check=True)
    subprocess.run([str(tools / f"apksigner{BAT}"), "verify", str(out)], check=True)
    print(f"APK v{VERSION} ({', '.join(abis)}) : {len(files)} fichiers ({size / 1e6:.1f} Mo), "
          f"{out.stat().st_size / 1e6:.1f} Mo -> {out}")


if __name__ == "__main__":
    main()
