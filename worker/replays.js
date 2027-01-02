// 1.4.1 : replays gardes compresses (gzip, BLOB) dans la table replays : -27 % de place (les commandes du
// jeu sont deja compressees). Les anciens, en texte, restent lisibles ; research/tools/pack_replays.py les
// compresse une fois pour toutes. Le jeu recoit toujours le texte d'origine.

export async function through(bytes, stream) {
  const out = new Response(new Blob([bytes]).stream().pipeThrough(stream));
  return new Uint8Array(await out.arrayBuffer());
}

/// Texte du replay -> octets compresses (a garder en BLOB).
export function pack(text) {
  return through(new TextEncoder().encode(text), new CompressionStream("gzip"));
}

/// BLOB, que D1 rend en tableau ou en ArrayBuffer.
export function bytesOf(v) {
  return v instanceof Uint8Array ? v : Array.isArray(v) ? Uint8Array.from(v) : new Uint8Array(v);
}

/// Valeur lue en base (texte d'avant 1.4.1, ou BLOB) -> texte.
export async function unpack(v) {
  if (v === null || v === undefined) return null;
  if (typeof v === "string") return v;
  return new TextDecoder().decode(await through(bytesOf(v), new DecompressionStream("gzip")));
}
