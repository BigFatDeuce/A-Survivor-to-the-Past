// Site du jeu (1.5.1) : langue, onglets, musique, armes et fusions, personnages, classements.
// DATA est rempli par research/tools/make_site.py ; les textes viennent de i18n/<langue>.json.
(() => {
  'use strict';
  const D = {"langs":["en","fr","de","es","it","pt","ja"],"base":["sword","bow","boomerang","fire_rod","ice_rod","hammer","bombs","byrna","hookshot","magic_powder","cane_of_somaria","bees","slingshot","roc_feather","lantern","gust_jar","ocarina","din_fire","flute"],"fusions":[["combat_sword","sword","heart_container"],["master_sword","sword","mirror_shield"],["silver_bow","bow","quiver"],["magic_boomerang","boomerang","flippers"],["bombos","fire_rod","lamp"],["ether","ice_rod","half_magic"],["quake","hammer","power_glove"],["super_bomb","bombs","mirror_shield"],["powder_keg","bombs","bomb_bag"],["fairy_ring","byrna","magic_cape"],["longshot","hookshot","pegasus_boots"],["witch_powder","magic_powder","mushroom"],["great_somaria","cane_of_somaria","book_of_mudora"],["golden_bees","bees","bug_net"],["hyper_slingshot","slingshot","quiver"],["roc_cape","roc_feather","pegasus_boots"],["blue_lantern","lantern","half_magic"],["vaati_jar","gust_jar","magic_cape"],["ocarina_of_time","ocarina","book_of_mudora"],["din_wrath","din_fire","lamp"],["great_flight","flute","cucco"]],"locks":{"master_sword":"ganon","powder_keg":"arrghus","slingshot":"hinox","roc_feather":"lanmola","lantern":"helmasaur_king","gust_jar":"arrghus","ocarina":"moldorm","din_fire":"agahnim"},"maps":["hyrule_field","desert","death_mountain","hyrule_castle","dark_palace","swamp","lost_woods","thieves_town","ice_lake","pyramid","pyramid_wtf","boss_rush"],"curtain":["pyramid_wtf","boss_rush"],"order":[["link","sword",0,[["Might",0.1],["Armor",3.0],["Luck",-0.3],["MaxHp",-10.0]],null,""],["link_oot","sword",0,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Win","hyrule_castle"],""],["zspr_arrghus","byrna",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","arrghus"],""],["zspr_bsboy","hookshot",0,[["Might",0.1],["Area",0.1],["MoveSpeed",-0.1],["MaxHp",-10.0]],["Shop",1500],""],["zspr_bsgirl","fire_rod",0,[["Speed",0.4],["Growth",0.15],["DashCooldown",0.25],["MaxHp",-10.0]],["Win","swamp"],""],["zspr_bigkey","cane_of_somaria",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Slain","snapdragon"],""],["zspr_blacksmithlink","hammer",0,[["Might",0.15],["Armor",1.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",4000],""],["zspr_bob","cane_of_somaria",0,[["Speed",0.4],["Luck",0.3],["MaxHp",5.0],["Growth",-0.2],["Might",-0.05]],["Kills",64000],""],["zspr_bottle_o_goo","cane_of_somaria",0,[["Area",0.1],["Magnet",0.4],["DashCooldown",0.25],["MaxHp",-10.0]],["Win","ice_lake"],""],["zspr_botw_link","bow",0,[["Might",0.15],["DashCooldown",-0.2],["Duration",-0.3],["MaxHp",-5.0]],["Win","swamp"],""],["zspr_botw_zelda","cane_of_somaria",0,[["Growth",0.15],["Magnet",0.32],["Might",-0.2]],["Kills",700],""],["zspr_casual_zelda","sword",0,[["Magnet",0.4],["Duration",0.25],["Cooldown",0.15]],["Shop",10000],""],["zspr_cdilink","sword",0,[["Speed",0.35],["Luck",0.26],["MaxHp",5.0],["DashCooldown",0.2],["Might",-0.15]],["Shop",1500],""],["zspr_cucco","bees",0,[["Cooldown",-0.04],["MoveSpeed",0.2],["MaxHp",-15.0]],["Shop",5000],""],["zspr_darkboy","cane_of_somaria",0,[["Area",0.1],["MoveSpeed",0.15],["DashCooldown",0.3],["MaxHp",-10.0]],["Bosses",113],""],["zspr_darklink_tunic","sword",0,[["Might",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Kills",42000],""],["zspr_darkzelda","magic_powder",0,[["Might",0.15],["Duration",0.15],["Area",-0.2]],["Win","death_mountain"],""],["zspr_darkzora","fire_rod",0,[["Magnet",0.4],["Cooldown",-0.03],["MaxHp",5.0],["DashCooldown",0.25],["Might",-0.15]],["Shop",6500],""],["zspr_demonlink","ice_rod",0,[["Growth",0.15],["Magnet",0.32],["Area",-0.2]],["Level",15],""],["zspr_ezlo","magic_powder",0,[["Growth",0.15],["Duration",0.2],["MaxHp",-15.0]],["Shop",4000],""],["zspr_fierce_deity_link","sword",0,[["Might",0.1],["Area",0.1],["MoveSpeed",-0.1],["MaxHp",-10.0]],["Kills",48000],""],["zspr_foxlink","fire_rod",0,[["Luck",0.26],["Area",0.15],["Might",-0.2]],["Level",50],""],["zspr_froglink","hookshot",0,[["Magnet",0.32],["Growth",0.15],["MaxHp",-15.0]],["Level",55],""],["ganondorf","sword",0,[["Might",0.1],["Armor",1.0],["MaxHp",5.0],["MoveSpeed",-0.1],["DashCooldown",0.3],["Cooldown",0.04]],["AllOthers",null],""],["zspr_pridelink","boomerang",0,[["Cooldown",-0.03],["Armor",3.0],["MaxHp",5.0],["Area",-0.2]],["Kills",18000],""],["zspr_gbc_link","sword",0,[["MoveSpeed",0.2],["Cooldown",-0.03],["Growth",-0.15],["MaxHp",-5.0]],["Slain","moldorm"],""],["zspr_hardhat_beetle","byrna",0,[["Armor",4.0],["MaxHp",5.0],["Might",-0.2]],["Slain","hardhat"],""],["zspr_linkhatcolor","ice_rod",0,[["MoveSpeed",0.15],["Duration",0.2],["DashCooldown",0.2],["MaxHp",-10.0]],["Bosses",15],""],["zspr_headlesslink","ice_rod",0,[["Cooldown",-0.04],["Might",0.15],["Area",-0.2]],["Slain","blind"],""],["zspr_hero_of_hyrule","sword",0,[["Growth",0.2],["Might",0.05],["DashCooldown",0.3],["MaxHp",-10.0]],["Bosses",134],""],["zspr_hint_tile","cane_of_somaria",0,[["Area",0.1],["Magnet",0.32],["Growth",-0.15],["MaxHp",-5.0]],["Shop",4000],""],["zspr_hoarder_bush","byrna",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Shop",2000],""],["zspr_hoarder_pot","byrna",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Kills",173000],""],["zspr_hoarder_rock","bombs",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Shop",3000],""],["zspr_hyruleknight","sword",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",6500],""],["zspr_soldiersprite","sword",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",12500],""],["zspr_informant_woman","fire_rod",0,[["DashCooldown",-0.2],["Magnet",0.32],["MaxHp",5.0],["Cooldown",0.15]],["Level",21],""],["zspr_invisibleman","byrna",0,[["Armor",3.0],["Growth",0.1],["Speed",-0.2],["MaxHp",-10.0]],["Kills",31000],""],["zspr_kholdstare","ice_rod",0,[["Armor",4.0],["Area",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","kholdstare"],""],["zspr_korok","gust_jar",0,[["Luck",0.26],["Magnet",0.4],["Might",0.05],["MaxHp",-15.0]],["Level",22],""],["zspr_linja","sword",0,[["Area",0.1],["Duration",0.2],["DashCooldown",0.2],["MaxHp",-10.0]],["Win","death_mountain"],""],["link_fsa","sword",0,[["Cooldown",-0.04],["MaxHp",10.0],["Might",-0.2]],["Win","lost_woods"],""],["link_awakening","magic_powder",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Win","ice_lake"],""],["link_minish","boomerang",0,[["Luck",0.26],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","hyrule_field"],""],["link_nes","bow",0,[["Cooldown",-0.04],["Speed",0.4],["MaxHp",5.0],["Might",-0.15],["Area",-0.05]],["Level",25],""],["link_ooa","fire_rod",0,[["Area",0.1],["Duration",0.2],["Speed",-0.25],["MaxHp",-10.0]],["Win","death_mountain"],""],["link_capless","bombs",0,[["Might",0.1],["Area",0.05],["Armor",1.0],["Cooldown",0.09],["MoveSpeed",-0.1]],["Kills",3000],""],["deku_link","bees",0,[["Duration",0.3],["Magnet",0.32],["MaxHp",-15.0]],["Level",30],""],["zspr_link_redrawn","magic_powder",0,[["Area",0.1],["Armor",3.0],["Might",-0.2]],["Shop",2000],""],["zspr_little_hylian","sword",0,[["Cooldown",-0.04],["Magnet",0.32],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Shop",10000],""],["zspr_lynel_botw","bow",0,[["Might",0.15],["MaxHp",5.0],["DashCooldown",0.3],["Cooldown",0.11]],["Slain","lynel"],""],["zspr_maiden","fire_rod",0,[["Area",0.15],["Cooldown",-0.03],["Might",-0.2]],["Kills",15000],""],["zspr_mangalink","hammer",0,[["Might",0.15],["DashCooldown",-0.2],["Luck",-0.3],["MaxHp",-10.0]],["Shop",12500],""],["zspr_marin","ocarina",0,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Bosses",12],""],["zspr_medallions","cane_of_somaria",0,[["Duration",0.3],["Speed",0.4],["Might",-0.2]],["Shop",4000],""],["zspr_medli","flute",0,[["Duration",0.25],["MoveSpeed",0.15],["MaxHp",-15.0]],["Level",37],""],["zspr_ganon","boomerang",0,[["Might",0.15],["Armor",1.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",6500],""],["zspr_minish_link","sword",0,[["Cooldown",-0.04],["Magnet",0.32],["MaxHp",5.0],["Might",-0.2]],["Slain","stalfos_knight"],""],["zspr_moblin","bow",0,[["MaxHp",10.0],["Might",0.05],["Luck",-0.2],["Cooldown",0.12]],["Slain","moblin"],""],["zspr_modernlink","cane_of_somaria",0,[["Growth",0.15],["Magnet",0.32],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",15000],""],["zspr_moosh","roc_feather",0,[["MaxHp",10.0],["Might",0.05],["MoveSpeed",-0.15],["Cooldown",0.06]],["Slain","soldier_green"],""],["zspr_naturelink","sword",0,[["DashCooldown",-0.3],["Duration",0.35],["Area",-0.2]],["Shop",3000],""],["zspr_navi","byrna",0,[["Growth",0.2],["DashCooldown",-0.2],["MaxHp",-15.0]],["Kills",1200],""],["zspr_negativelink","boomerang",0,[["Might",0.15],["Duration",0.1],["Growth",-0.15],["MaxHp",-5.0]],["Win","pyramid"],""],["zspr_oldman","lantern",0,[["Growth",0.15],["Magnet",0.24],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Win","death_mountain"],""],["zspr_outlinelink","fire_rod",0,[["Speed",0.4],["Area",0.1],["Luck",-0.3],["MaxHp",-10.0]],["Slain","hinox"],""],["zspr_parallelworldslink","byrna",0,[["Armor",3.0],["Regen",0.25],["MaxHp",5.0],["Luck",-0.25],["Might",-0.15]],["Shop",3000],""],["zspr_penguinlink","ice_rod",0,[["Growth",0.1],["Might",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",10000],""],["zspr_pinkribbonlink","hammer",0,[["Speed",0.4],["Duration",0.3],["Cooldown",0.15]],["Win","dark_palace"],""],["zspr_purplechest_bottle","cane_of_somaria",0,[["Duration",0.3],["MoveSpeed",0.1],["Luck",-0.3],["MaxHp",-10.0]],["Kills",6500],""],["zspr_rainbowlink","sword",0,[["Duration",0.3],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Bosses",56],""],["zspr_rat","bees",0,[["Growth",0.1],["Armor",3.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","rat"],""],["zspr_robotlink","bow",0,[["Area",0.15],["Cooldown",-0.03],["Growth",-0.15],["MaxHp",-5.0]],["Win","death_mountain"],""],["zspr_santahat_link","cane_of_somaria",0,[["Area",0.15],["DashCooldown",-0.2],["Might",-0.2]],["Win","hyrule_castle"],""],["zspr_santalink","byrna",0,[["DashCooldown",-0.25],["Armor",4.0],["Growth",-0.15],["MaxHp",-5.0]],["Slain","rat"],""],["shadow_link","sword",0,[["Might",0.15],["Cooldown",-0.04],["Luck",-0.2],["Growth",-0.2]],["Slain","ganon"],""],["sheik","bow",0,[["MoveSpeed",0.2],["DashCooldown",-0.2],["Might",-0.2]],["Slain","vitreous"],""],["skull_kid","ocarina",0,[["Luck",0.3],["Duration",0.35],["MaxHp",-15.0]],["Slain","mothula"],""],["zspr_stalfos","boomerang",0,[["Regen",0.3],["Might",0.15],["Armor",-3.0],["MaxHp",-5.0]],["Slain","stalfos"],""],["zspr_staticlink","hookshot",0,[["DashCooldown",-0.2],["Magnet",0.32],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Level",60],""],["zspr_superbomb","bombs",0,[["Might",0.1],["Area",0.1],["MoveSpeed",-0.1],["MaxHp",-10.0]],["Win","desert"],""],["zspr_superbunny","bees",0,[["MoveSpeed",0.2],["Area",0.05],["Growth",-0.15],["MaxHp",-5.0]],["Level",48],""],["zspr_tetra","bombs",0,[["Luck",0.26],["Magnet",0.4],["Might",0.05],["MaxHp",-15.0]],["Level",36],""],["zspr_thief","boomerang",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Bosses",144],""],["zspr_tile","cane_of_somaria",0,[["Cooldown",-0.03],["DashCooldown",-0.25],["MaxHp",5.0],["MoveSpeed",-0.1],["Might",-0.1]],["Bosses",13],""],["zspr_tingle","magic_powder",0,[["Magnet",0.32],["Growth",0.15],["MaxHp",-15.0]],["Shop",3000],""],["toon_link","hookshot",0,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Slain","blind"],""],["zspr_totem_links","hookshot",0,[["MoveSpeed",0.2],["Cooldown",-0.04],["Area",-0.2]],["Win","hyrule_castle"],""],["zspr_twilightprincesszelda","bow",0,[["Speed",0.35],["Luck",0.26],["MaxHp",5.0],["Might",-0.2]],["Slain","soldier_blue"],""],["zspr_linktuniccolor","cane_of_somaria",0,[["Duration",0.25],["Regen",0.3],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Slain","ropa"],""],["zspr_vanillalink","ice_rod",0,[["Growth",0.1],["Area",0.1],["Might",-0.2]],["Level",35],""],["zspr_vitreous","bees",0,[["Area",0.1],["Armor",2.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","vitreous"],""],["zspr_wizzrobe","fire_rod",0,[["DashCooldown",-0.2],["Area",0.15],["MaxHp",-15.0]],["Shop",15000],""],["zspr_wolf_link","fire_rod",0,[["DashCooldown",-0.2],["Regen",0.2],["MaxHp",10.0],["Luck",-0.3],["Might",-0.15]],["Win","lost_woods"],""],["zspr_wolf_link_tp","sword",0,[["MoveSpeed",0.15],["Might",0.1],["Armor",-2.0],["MaxHp",-10.0]],["Kills",13000],""],["zelda","cane_of_somaria",0,[["Duration",0.25],["Growth",0.05],["Cooldown",-0.04],["Might",-0.2]],["Bosses",5],""],["sea_zora","fire_rod",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","arrghus"],""],["zspr_beau","sword",1,[["Armor",4.0],["MoveSpeed",0.1],["Cooldown",0.15]],["Bosses",2],"Animal Crossing"],["zspr_rover","magic_powder",1,[["Area",0.1],["Luck",0.3],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","eyegore"],"Animal Crossing"],["zspr_ness","fire_rod",1,[["Luck",0.26],["Area",0.15],["MaxHp",-15.0]],["Bosses",91],"EarthBound"],["zspr_paula","fire_rod",1,[["Area",0.15],["Cooldown",-0.04],["MaxHp",-15.0]],["Kills",113000],"EarthBound"],["zspr_pokey","cane_of_somaria",1,[["MoveSpeed",0.2],["Area",0.05],["Might",-0.2]],["Shop",8000],"EarthBound"],["blue_falcon","fire_rod",1,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Level",35],"F-Zero"],["game_watch","hammer",1,[["Luck",0.26],["Might",0.15],["MaxHp",-15.0]],["Shop",50000],"Game & Watch"],["zspr_gooey","hookshot",1,[["Regen",0.2],["MaxHp",10.0],["Might",-0.15]],["Kills",200000],"Kirby"],["zspr_kirby_meta","gust_jar",1,[["Growth",0.15],["MaxHp",5.0],["Might",-0.2]],["Level",16],"Kirby"],["zspr_kirby_d3","gust_jar",1,[["Duration",0.3],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",12500],"Kirby"],["kirby_falcon","din_fire",1,[["Might",0.2],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","flail_knight"],"Kirby"],["kirby_gw","magic_powder",1,[["Luck",0.26],["Duration",0.35],["Might",-0.2]],["Bosses",10],"Kirby"],["zspr_metroid","magic_powder",1,[["Regen",0.3],["MaxHp",10.0],["MoveSpeed",-0.1],["Might",-0.1]],["Level",17],"Metroid"],["zspr_samus","bow",1,[["Speed",0.35],["Might",0.15],["DashCooldown",0.3],["MaxHp",-10.0]],["Level",27],"Metroid"],["zspr_samus_classic","bombs",1,[["Armor",4.0],["Area",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",2000],"Metroid"],["zspr_samus_sm","bow",1,[["Armor",3.0],["Speed",0.4],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",2000],"Metroid"],["zspr_zerosuitsamus","hookshot",1,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Shop",1000],"Metroid"],["zspr_bronzor","byrna",1,[["Armor",3.0],["Duration",0.2],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",10000],"Pokémon"],["zspr_charizard","fire_rod",1,[["Might",0.1],["Area",0.1],["Armor",-2.0],["MaxHp",-10.0]],["Kills",27000],"Pokémon"],["zspr_decidueye","bow",1,[["Speed",0.4],["DashCooldown",-0.3],["Might",0.05],["MaxHp",-15.0]],["Bosses",103],"Pokémon"],["zspr_dragonite","ocarina",1,[["Might",0.15],["MaxHp",5.0],["DashCooldown",0.3],["Cooldown",0.11]],["Shop",6500],"Pokémon"],["zspr_kecleon","hookshot",1,[["Luck",0.3],["DashCooldown",-0.25],["MaxHp",5.0],["Might",-0.2]],["Shop",1500],"Pokémon"],["zspr_lapras","ice_rod",1,[["MaxHp",10.0],["Armor",2.0],["MoveSpeed",-0.15],["Might",-0.1]],["Level",12],"Pokémon"],["zspr_lucario","lantern",1,[["Might",0.15],["DashCooldown",-0.25],["Armor",-2.0],["MaxHp",-10.0]],["Bosses",6],"Pokémon"],["magikarp","roc_feather",1,[["Luck",0.26],["Magnet",0.32],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",1000000],"Pokémon"],["zspr_missingno","sword",1,[["Luck",0.26],["Magnet",0.4],["Might",0.05],["MaxHp",-15.0]],["Shop",20000],"Pokémon"],["zspr_pikachu","magic_powder",1,[["MoveSpeed",0.2],["Cooldown",-0.04],["MaxHp",-15.0]],["Level",23],"Pokémon"],["zspr_psyduck","ice_rod",1,[["Area",0.1],["Duration",0.2],["Growth",-0.15],["MaxHp",-5.0]],["Kills",4900],"Pokémon"],["zspr_shuppet","magic_powder",1,[["DashCooldown",-0.25],["Duration",0.35],["MaxHp",-15.0]],["Bosses",3],"Pokémon"],["zspr_slowpoke","ice_rod",1,[["MaxHp",10.0],["Regen",0.3],["MoveSpeed",-0.1],["Might",-0.1]],["Shop",3000],"Pokémon"],["zspr_squirtle","ice_rod",1,[["Armor",3.0],["Cooldown",-0.03],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",2000],"Pokémon"],["zspr_vaporeon","ice_rod",1,[["Armor",4.0],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Win","hyrule_field"],"Pokémon"],["zspr_inkling","bow",1,[["Cooldown",-0.04],["MoveSpeed",0.2],["Armor",-2.0],["MaxHp",-10.0]],["Shop",4000],"Splatoon"],["arwing","bow",1,[["Speed",0.4],["Cooldown",-0.04],["MoveSpeed",0.1],["MaxHp",-15.0]],["Kills",25000],"Star Fox"],["zspr_bandit","byrna",1,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Shop",15000],"Super Mario"],["zspr_birdo","slingshot",1,[["Speed",0.4],["Cooldown",-0.04],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Level",54],"Super Mario"],["zspr_boo","magic_powder",1,[["DashCooldown",-0.3],["Duration",0.3],["Might",-0.2]],["Slain","boo"],"Super Mario"],["zspr_boo_two","magic_powder",1,[["DashCooldown",-0.2],["Luck",0.26],["Might",0.1],["MaxHp",-15.0]],["Slain","boo"],"Super Mario"],["zspr_bowser","fire_rod",1,[["Might",0.1],["Armor",1.0],["MaxHp",5.0],["MoveSpeed",-0.1],["DashCooldown",0.3],["Cooldown",0.04]],["Shop",1500],"Super Mario"],["zspr_bowsette","fire_rod",1,[["Might",0.15],["Armor",1.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",52],"Super Mario"],["zspr_bowsette_red","din_fire",1,[["Might",0.15],["Area",0.05],["DashCooldown",0.25],["MaxHp",-10.0]],["Level",34],"Super Mario"],["zspr_bullet_bill","bombs",1,[["Might",0.1],["MoveSpeed",0.15],["DashCooldown",0.3],["MaxHp",-10.0]],["Kills",2800],"Super Mario"],["zspr_toadette_captain","bombs",1,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["DashCooldown",0.2],["Might",-0.15]],["Win","lost_woods"],"Super Mario"],["zspr_catboo","magic_powder",1,[["MoveSpeed",0.2],["Area",0.05],["Speed",-0.3],["MaxHp",-10.0]],["Level",58],"Super Mario"],["zspr_cheepcheep","ice_rod",1,[["MoveSpeed",0.2],["Speed",0.35],["MaxHp",-15.0]],["Shop",4000],"Super Mario"],["zspr_geno","bow",1,[["Speed",0.35],["Luck",0.23],["Might",0.1],["MaxHp",-15.0]],["Shop",6500],"Super Mario"],["zspr_goomba","slingshot",1,[["Growth",0.15],["MaxHp",5.0],["Might",-0.2]],["Bosses",3],"Super Mario"],["zspr_lakitu","bombs",1,[["MoveSpeed",0.2],["Area",0.05],["MaxHp",-15.0]],["Bosses",24],"Super Mario"],["zspr_luigi","gust_jar",1,[["DashCooldown",-0.2],["Magnet",0.32],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Win","swamp"],"Super Mario"],["zspr_mallow_cat","hammer",1,[["Speed",0.35],["Armor",4.0],["Growth",-0.15],["MaxHp",-5.0]],["Shop",15000],"Super Mario"],["mario","roc_feather",1,[["DashCooldown",-0.25],["Luck",0.3],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Bosses",15],"Super Mario"],["zspr_mariocappy","boomerang",1,[["MoveSpeed",0.2],["DashCooldown",-0.25],["Armor",-2.0],["MaxHp",-10.0]],["Slain","kholdstare"],"Super Mario"],["shy_guy","ice_rod",1,[["Luck",0.3],["MaxHp",10.0],["Growth",-0.2],["Might",-0.05]],["Kills",15000],"Super Mario"],["zspr_piranha_plant","fire_rod",1,[["MaxHp",10.0],["Armor",2.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","zora"],"Super Mario"],["zspr_mushy","byrna",1,[["Duration",0.3],["DashCooldown",-0.25],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",1000],"Super Mario"],["zspr_peach","bombs",1,[["Luck",0.3],["DashCooldown",-0.25],["MaxHp",5.0],["Might",-0.2]],["Shop",10000],"Super Mario"],["zspr_roykoopa","hammer",1,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Bosses",2],"Super Mario"],["zspr_shy_gal","hookshot",1,[["DashCooldown",-0.2],["Might",0.15],["Speed",-0.3],["MaxHp",-10.0]],["Shop",5000],"Super Mario"],["zspr_mario_tanooki","roc_feather",1,[["Armor",4.0],["DashCooldown",-0.25],["Might",-0.2]],["Win","ice_lake"],"Super Mario"],["zspr_toad","bombs",1,[["MoveSpeed",0.2],["Cooldown",-0.04],["Might",-0.2]],["Slain","moblin"],"Super Mario"],["zspr_toadette","bombs",1,[["MoveSpeed",0.2],["Luck",0.26],["MaxHp",-15.0]],["Win","desert"],"Super Mario"],["zspr_vivian","fire_rod",1,[["DashCooldown",-0.2],["Area",0.15],["MaxHp",-15.0]],["Shop",5000],"Super Mario"],["zspr_wario","hammer",1,[["Might",0.1],["Magnet",0.32],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Bosses",118],"Super Mario"],["zspr_yoshi","hookshot",1,[["Magnet",0.32],["DashCooldown",-0.2],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Win","dark_palace"],"Super Mario"],["zspr_magus","magic_powder",2,[["Area",0.1],["Might",0.1],["MaxHp",-15.0]],["Shop",5000],"Chrono Trigger"],["co_esquie","magic_powder",2,[["MaxHp",5.0],["Area",0.1],["MoveSpeed",-0.1],["Might",-0.1]],["Shop",5000],"Clair Obscur: Expedition 33"],["co_gustave","sword",2,[["Might",0.15],["Cooldown",-0.03],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",1500],"Clair Obscur: Expedition 33"],["co_lune","fire_rod",2,[["Area",0.15],["Cooldown",-0.04],["MaxHp",-15.0]],["Shop",3000],"Clair Obscur: Expedition 33"],["co_maelle","sword",2,[["MoveSpeed",0.2],["Luck",0.26],["MaxHp",-15.0]],["Shop",2000],"Clair Obscur: Expedition 33"],["co_monoco","hammer",2,[["Might",0.15],["Armor",1.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",4000],"Clair Obscur: Expedition 33"],["co_sciel","boomerang",2,[["Luck",0.26],["Duration",0.35],["Might",-0.2]],["Shop",3000],"Clair Obscur: Expedition 33"],["co_verso","sword",2,[["Might",0.15],["Luck",0.26],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",6500],"Clair Obscur: Expedition 33"],["zspr_slime","roc_feather",2,[["Luck",0.3],["Growth",0.15],["Might",-0.2]],["Shop",12500],"Dragon Quest"],["zspr_blackmage","fire_rod",2,[["Area",0.1],["Might",0.1],["MaxHp",-15.0]],["Kills",8700],"Final Fantasy"],["zspr_boco","roc_feather",2,[["MoveSpeed",0.2],["DashCooldown",-0.2],["Might",-0.2]],["Level",14],"Final Fantasy"],["zspr_cactuar","slingshot",2,[["DashCooldown",-0.25],["MoveSpeed",0.2],["MaxHp",-15.0]],["Bosses",108],"Final Fantasy"],["zspr_celes","ice_rod",2,[["Might",0.1],["Armor",3.0],["Luck",-0.3],["MaxHp",-10.0]],["Slain","trinexx"],"Final Fantasy"],["zspr_locke_merchant","sword",2,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Slain","ganon"],"Final Fantasy"],["zspr_freya","roc_feather",2,[["Might",0.1],["MoveSpeed",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Win","hyrule_castle"],"Final Fantasy"],["zspr_kain","roc_feather",2,[["Might",0.15],["DashCooldown",-0.25],["Area",-0.2]],["Kills",900],"Final Fantasy"],["zspr_kefka","fire_rod",2,[["Might",0.1],["Area",0.1],["MaxHp",-15.0]],["Shop",10000],"Final Fantasy"],["zspr_lest","cane_of_somaria",2,[["Duration",0.3],["Magnet",0.32],["Might",-0.2]],["Bosses",8],"Final Fantasy"],["zspr_locke","sword",2,[["Luck",0.26],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","thieves_town"],"Final Fantasy"],["zspr_mog","ocarina",2,[["Luck",0.26],["Regen",0.2],["Might",0.15],["MaxHp",-15.0]],["Win","pyramid"],"Final Fantasy"],["zspr_red_mage","fire_rod",2,[["Area",0.1],["Might",0.1],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",6500],"Final Fantasy"],["zspr_rydia","bees",2,[["Duration",0.3],["Growth",0.1],["MaxHp",-15.0]],["Bosses",3],"Final Fantasy"],["zspr_squall","sword",2,[["Might",0.15],["Luck",0.26],["Growth",-0.15],["MaxHp",-5.0]],["Level",47],"Final Fantasy"],["zspr_terra","fire_rod",2,[["Might",0.1],["Area",0.1],["MaxHp",-15.0]],["Bosses",11],"Final Fantasy"],["zspr_ultros","hookshot",2,[["Area",0.1],["MaxHp",5.0],["Growth",-0.1],["Might",-0.1]],["Shop",10000],"Final Fantasy"],["vivi","fire_rod",2,[["Area",0.15],["Cooldown",-0.04],["MaxHp",-15.0]],["Slain","kholdstare"],"Final Fantasy"],["zspr_whitemage","byrna",2,[["Regen",0.3],["Duration",0.25],["MaxHp",5.0],["Might",-0.2]],["Shop",1500],"Final Fantasy"],["zspr_will","flute",2,[["DashCooldown",-0.3],["Growth",0.15],["Might",-0.2]],["Level",20],"Illusion of Gaia"],["zspr_sora","sword",2,[["MoveSpeed",0.2],["Might",0.05],["Luck",-0.3],["MaxHp",-10.0]],["Shop",20000],"Kingdom Hearts"],["zspr_sora_kh1","sword",2,[["Area",0.1],["Magnet",0.32],["Growth",-0.15],["MaxHp",-5.0]],["Level",41],"Kingdom Hearts"],["zspr_dekar","sword",2,[["Might",0.15],["MaxHp",5.0],["Growth",-0.15],["Cooldown",0.07]],["Slain","gibdo"],"Lufia"],["zspr_selan","bow",2,[["MoveSpeed",0.2],["Cooldown",-0.04],["Speed",-0.3],["MaxHp",-10.0]],["Slain","mothula"],"Lufia"],["zspr_cornelius","sword",2,[["Cooldown",-0.04],["Speed",0.3],["MaxHp",5.0],["Growth",-0.1],["Might",-0.1]],["Shop",15000],"Odin Sphere"],["zspr_popoi","boomerang",2,[["Luck",0.26],["Cooldown",-0.04],["MaxHp",5.0],["Growth",-0.1],["Might",-0.1]],["Slain","popo"],"Secret of Mana"],["zspr_primm","bombs",2,[["MoveSpeed",0.2],["Luck",0.26],["Speed",-0.3],["MaxHp",-10.0]],["Shop",5000],"Secret of Mana"],["zspr_jack_frost","ice_rod",2,[["Cooldown",-0.03],["Might",0.15],["Growth",-0.15],["MaxHp",-5.0]],["Shop",1000],"Shin Megami Tensei"],["zspr_blazer","sword",2,[["Might",0.1],["Growth",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Win","dark_palace"],"Soul Blazer"],["zspr_garnet","bees",2,[["Regen",0.2],["Growth",0.25],["MaxHp",-15.0]],["Shop",1000],"Steven Universe"],["zspr_asuna","sword",2,[["Cooldown",-0.04],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","swamp"],"Sword Art Online"],["zspr_ark","sword",2,[["MoveSpeed",0.2],["DashCooldown",-0.25],["Armor",-2.0],["MaxHp",-10.0]],["Shop",8000],"Terranigma"],["zspr_ark_dorana","sword",2,[["Might",0.15],["DashCooldown",-0.25],["MaxHp",-15.0]],["Level",19],"Terranigma"],["zspr_adol","sword",2,[["Might",0.1],["MoveSpeed",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Slain","buzz_blob"],"Ys"],["zspr_yunica","hammer",2,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Kills",24000],"Ys"],["zspr_gretis","bees",2,[["Area",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Shop",8000],""],["zspr_niddraig","hammer",2,[["Magnet",0.32],["DashCooldown",-0.25],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Level",13],""],["zspr_hat_kid","sword",3,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Shop",20000],"A Hat in Time"],["zspr_ema_skye","magic_powder",3,[["Luck",0.3],["Growth",0.15],["Might",-0.2]],["Slain","helmasaur_king"],"Ace Attorney"],["zspr_phoenix_wright","magic_powder",3,[["Magnet",0.4],["Might",0.1],["Growth",-0.15],["MaxHp",-5.0]],["Kills",7500],"Ace Attorney"],["crewmate","bombs",3,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Kills",8000],"Among Us"],["zspr_jason_frudnick","bow",3,[["Speed",0.4],["Magnet",0.24],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",20000],"Blaster Master"],["simon","hookshot",3,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Slain","agahnim"],"Castlevania"],["zspr_badeline","fire_rod",3,[["Might",0.15],["DashCooldown",-0.2],["Luck",-0.3],["MaxHp",-10.0]],["Kills",800],"Celeste"],["zspr_madeline","sword",3,[["DashCooldown",-0.25],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","hyrule_field"],"Celeste"],["zspr_conker","slingshot",3,[["Luck",0.26],["Might",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Level",40],"Conker"],["zspr_terry","hammer",3,[["Might",0.15],["MaxHp",5.0],["DashCooldown",0.3],["Cooldown",0.11]],["Kills",10000],"Contact"],["zspr_cadence","sword",3,[["Cooldown",-0.04],["Might",0.15],["DashCooldown",0.25],["MaxHp",-10.0]],["Slain","bari"],"Crypt of the NecroDancer"],["zspr_solaire","sword",3,[["Armor",4.0],["Might",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Kills",85000],"Dark Souls"],["zspr_shadow","bow",3,[["MoveSpeed",0.2],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Win","desert"],"Final Fantasy"],["zspr_hollow_knight","sword",3,[["DashCooldown",-0.25],["Might",0.15],["MaxHp",-15.0]],["Shop",2000],"Hollow Knight"],["zspr_hollow_knight_winter","sword",3,[["DashCooldown",-0.3],["Cooldown",-0.03],["Might",0.1],["MaxHp",-15.0]],["Win","ice_lake"],"Hollow Knight"],["zspr_trogdor","din_fire",3,[["Might",0.15],["Area",0.05],["DashCooldown",0.25],["MaxHp",-10.0]],["Kills",5700],"Homestar Runner"],["zspr_corona","magic_powder",3,[["Speed",0.4],["Cooldown",-0.04],["MaxHp",5.0],["Area",-0.2]],["Win","lost_woods"],"King's Quest"],["zspr_king_graham","slingshot",3,[["Luck",0.3],["Growth",0.15],["Might",-0.2]],["Level",29],"King's Quest"],["ashe","bow",3,[["Cooldown",-0.03],["Speed",0.35],["Might",0.1],["MaxHp",-10.0],["Armor",-2.0]],["Shop",3000],"League of Legends"],["shaco","cane_of_somaria",3,[["Luck",0.26],["DashCooldown",-0.2],["Might",0.1],["MaxHp",-15.0]],["Shop",3500],"League of Legends"],["zspr_megaman_x","bow",3,[["Speed",0.4],["Growth",0.15],["MaxHp",-15.0]],["Shop",12500],"Mega Man X"],["zspr_navirou","magic_powder",3,[["Armor",4.0],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","vulture"],"Monster Hunter Stories"],["noob_saibot","hookshot",3,[["DashCooldown",-0.25],["Might",0.15],["MaxHp",-15.0]],["Shop",3000],"Mortal Kombat"],["zspr_niko","lantern",3,[["Luck",0.26],["Growth",0.2],["MaxHp",-15.0]],["Shop",10000],"OneShot"],["zspr_ori","byrna",3,[["DashCooldown",-0.25],["MoveSpeed",0.2],["MaxHp",-15.0]],["Shop",1500],"Ori"],["zspr_clyde","byrna",3,[["Luck",0.26],["MoveSpeed",0.2],["Might",-0.2]],["Win","dark_palace"],"Pac-Man"],["zspr_brian","cane_of_somaria",3,[["Magnet",0.32],["MoveSpeed",0.15],["Speed",-0.25],["MaxHp",-10.0]],["Level",57],"Quest 64"],["zspr_rottytops","bees",3,[["Regen",0.3],["MaxHp",10.0],["MoveSpeed",-0.1],["Might",-0.1]],["Bosses",44],"Shantae"],["zspr_shantae","hookshot",3,[["MoveSpeed",0.2],["Duration",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Kills",500],"Shantae"],["zspr_plagueknight","bombs",3,[["Area",0.1],["Might",0.1],["MaxHp",-15.0]],["Shop",5000],"Shovel Knight"],["sonic","roc_feather",3,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Win","desert"],"Sonic the Hedgehog"],["zspr_porg_knight","hammer",3,[["Speed",0.4],["Cooldown",-0.04],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Bosses",50],"Star Wars"],["zspr_ryu","fire_rod",3,[["Might",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Kills",55000],"Street Fighter"],["zspr_supermeatboy","roc_feather",3,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Shop",8000],"Super Meat Boy"],["zspr_pyro","fire_rod",3,[["Area",0.1],["Duration",0.25],["Armor",-2.0],["MaxHp",-10.0]],["Bosses",124],"Team Fortress 2"],["isaac","slingshot",3,[["Cooldown",-0.03],["Speed",0.35],["Might",0.1],["MaxHp",-15.0]],["Shop",3000],"The Binding of Isaac"],["three_of_a_kind","boomerang",3,[["Luck",0.26],["MoveSpeed",0.2],["MaxHp",-15.0]],["Shop",2500],"The Legend of Zelda: Link's Awakening"],["zspr_cirno","ice_rod",3,[["Might",0.15],["Area",0.05],["Growth",-0.15],["MaxHp",-5.0]],["Slain","kodongo"],"Touhou Project"],["zspr_marisa","fire_rod",3,[["Might",0.15],["Luck",0.26],["Armor",-2.0],["MaxHp",-10.0]],["Shop",2000],"Touhou Project"],["zspr_momiji","sword",3,[["Armor",4.0],["DashCooldown",-0.25],["Growth",-0.15],["MaxHp",-5.0]],["Bosses",17],"Touhou Project"],["zspr_rumia","magic_powder",3,[["Duration",0.2],["Area",0.1],["Luck",-0.3],["MaxHp",-10.0]],["Shop",1500],"Touhou Project"],["zspr_ty","boomerang",3,[["Cooldown",-0.04],["MoveSpeed",0.2],["Armor",-2.0],["MaxHp",-10.0]],["Shop",20000],"Ty the Tasmanian Tiger"],["zspr_frisk","byrna",3,[["Regen",0.2],["DashCooldown",-0.2],["MaxHp",10.0],["Might",-0.2]],["Shop",5000],"Undertale and Deltarune"],["zspr_susie","hammer",3,[["Might",0.15],["MaxHp",5.0],["Luck",-0.25],["Cooldown",0.13]],["Shop",1000],"Undertale and Deltarune"],["zspr_valeera","sword",3,[["Luck",0.26],["DashCooldown",-0.2],["Might",0.1],["MaxHp",-15.0]],["Shop",15000],"Warcraft"],["zspr_abigail","magic_powder",3,[["Duration",0.3],["Area",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",6500],""],["zspr_alice","ice_rod",3,[["Growth",0.15],["DashCooldown",-0.25],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Win","death_mountain"],""],["zspr_hidari","bees",3,[["Magnet",0.32],["Speed",0.3],["MaxHp",5.0],["Area",-0.2]],["Shop",6500],""],["zspr_finn","sword",4,[["Might",0.15],["MoveSpeed",0.05],["Luck",-0.3],["MaxHp",-10.0]],["Bosses",35],"Adventure Time"],["zspr_princess_bubblegum","byrna",4,[["Might",0.1],["Magnet",0.4],["Growth",-0.15],["MaxHp",-5.0]],["Slain","zol"],"Adventure Time"],["zspr_aggretsuko","ocarina",4,[["Might",0.1],["Area",0.1],["Armor",-2.0],["MaxHp",-10.0]],["Shop",3000],"Aggretsuko"],["zspr_angry_video_game_nerd","bow",4,[["Cooldown",-0.04],["Speed",0.4],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Level",31],"Angry Video Game Nerd"],["zspr_ignignokt","bow",4,[["Speed",0.35],["Cooldown",-0.03],["Might",0.1],["MaxHp",-15.0]],["Shop",1000],"Aqua Teen Hunger Force"],["zspr_meatwad","bees",4,[["MaxHp",15.0],["Regen",0.2],["Growth",-0.15],["Might",-0.1]],["Shop",4000],"Aqua Teen Hunger Force"],["zspr_bananas_in_pyjamas","hammer",4,[["Speed",0.35],["Armor",4.0],["DashCooldown",0.25],["MaxHp",-10.0]],["Slain","keese"],"Bananas in Pyjamas"],["zspr_bobross","magic_powder",4,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Kills",4200],"Bob Ross"],["zspr_clifford","hammer",4,[["MaxHp",5.0],["Area",0.1],["MoveSpeed",-0.1],["Might",-0.1]],["Kills",1600],"Clifford"],["zspr_batman","boomerang",4,[["Armor",4.0],["DashCooldown",-0.25],["Magnet",-0.3],["MaxHp",-10.0]],["Slain","pengator"],"DC"],["zspr_future_trunks","sword",4,[["Might",0.1],["MoveSpeed",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Win","desert"],"Dragon Ball"],["zspr_vegeta","fire_rod",4,[["Might",0.1],["Growth",0.1],["Luck",-0.25],["MaxHp",-10.0]],["Slain","soldier_red"],"Dragon Ball"],["zspr_garfield","hammer",4,[["MaxHp",10.0],["Regen",0.3],["MoveSpeed",-0.1],["Might",-0.1]],["Level",28],"Garfield"],["zspr_katsura","bees",4,[["Duration",0.25],["Might",0.1],["Cooldown",0.15]],["Bosses",19],"Gintama"],["zspr_dipper","lantern",4,[["Growth",0.15],["Luck",0.3],["Might",-0.2]],["Kills",20000],"Gravity Falls"],["zspr_grunclestan","hammer",4,[["Luck",0.26],["Magnet",0.24],["MaxHp",5.0],["Growth",-0.1],["Might",-0.1]],["Kills",130000],"Gravity Falls"],["zspr_pete","ice_rod",4,[["DashCooldown",-0.25],["MoveSpeed",0.2],["Area",-0.2]],["Slain","lanmola"],"Harvest Moon"],["zspr_hello_kitty","bees",4,[["Luck",0.26],["Regen",0.2],["MaxHp",10.0],["Might",-0.2]],["Bosses",5],"Hello Kitty"],["zspr_deadpool_mythic","sword",4,[["Regen",0.3],["Might",0.15],["Armor",-3.0],["MaxHp",-5.0]],["Slain","octorok"],"Marvel"],["zspr_deadpool","bow",4,[["Regen",0.2],["Cooldown",-0.03],["MaxHp",10.0],["Armor",-3.0],["Might",-0.1]],["Shop",12500],"Marvel"],["zspr_littlepony","byrna",4,[["Duration",0.3],["Luck",0.3],["Growth",-0.15],["MaxHp",-5.0]],["Win","ice_lake"],"My Little Pony"],["gaara","gust_jar",4,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",3500],"Naruto"],["jiraiya","ocarina",4,[["Magnet",0.32],["Area",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",4500],"Naruto"],["kakashi","hookshot",4,[["Cooldown",-0.04],["Duration",0.35],["Might",-0.2]],["Shop",4000],"Naruto"],["konohamaru","bombs",4,[["Luck",0.26],["Growth",0.2],["MaxHp",-15.0]],["Shop",2000],"Naruto"],["might_guy","din_fire",4,[["Might",0.15],["MoveSpeed",0.05],["Luck",-0.3],["MaxHp",-10.0]],["Shop",4000],"Naruto"],["naruto","bees",4,[["Cooldown",-0.03],["Regen",0.2],["MaxHp",10.0],["Might",-0.2]],["Shop",2500],"Naruto"],["rock_lee","roc_feather",4,[["MoveSpeed",0.2],["DashCooldown",-0.25],["Area",-0.2]],["Shop",3000],"Naruto"],["sakura","hammer",4,[["Might",0.2],["Regen",0.2],["DashCooldown",0.3],["MaxHp",-10.0]],["Shop",2500],"Naruto"],["sasuke","fire_rod",4,[["Might",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Shop",3000],"Naruto"],["zabuza","sword",4,[["Might",0.05],["MaxHp",10.0],["Cooldown",0.14]],["Shop",3500],"Naruto"],["zspr_stan","sword",4,[["MoveSpeed",0.15],["Armor",2.0],["Speed",-0.2],["MaxHp",-10.0]],["Bosses",9],"Okage: Shadow King"],["zspr_luffy","hookshot",4,[["MaxHp",10.0],["Might",0.05],["Growth",-0.15],["Cooldown",0.05]],["Kills",600],"One Piece"],["zspr_saitama","hammer",4,[["Might",0.1],["Armor",3.0],["Growth",-0.15],["MaxHp",-5.0]],["Kills",1400],"One-Punch Man"],["luxo","lantern",4,[["Area",0.15],["MoveSpeed",0.05],["Might",-0.2]],["Shop",25000],"Pixar"],["zspr_power_ranger","sword",4,[["Regen",0.25],["Duration",0.3],["MaxHp",5.0],["Area",-0.2]],["Shop",4000],"Power Rangers"],["zspr_rick","bow",4,[["Growth",0.2],["Cooldown",-0.03],["MaxHp",-15.0]],["Win","hyrule_field"],"Rick and Morty"],["zspr_rocko","cane_of_somaria",4,[["Luck",0.26],["Regen",0.2],["MaxHp",10.0],["Might",-0.2]],["Slain","hardhat"],"Rocko's Modern Life"],["zspr_sailormoon","boomerang",4,[["Luck",0.26],["Duration",0.35],["Armor",-2.0],["MaxHp",-10.0]],["Slain","tektite"],"Sailor Moon"],["zspr_kenny_mccormick","bees",4,[["Growth",0.25],["Regen",0.2],["MaxHp",-15.0]],["Shop",5000],"South Park"],["zspr_spongebob","bees",4,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Shop",8000],"SpongeBob SquarePants"],["stormtrooper","bow",4,[["Armor",2.0],["Cooldown",-0.04],["MaxHp",5.0],["Luck",-0.25],["Might",-0.15]],["Shop",2500],"Star Wars"],["zspr_tmnt","sword",4,[["Armor",4.0],["DashCooldown",-0.25],["Luck",-0.3],["MaxHp",-10.0]],["Shop",12500],"Teenage Mutant Ninja Turtles"],["zspr_blossom","ice_rod",4,[["Cooldown",-0.04],["MoveSpeed",0.2],["MaxHp",-15.0]],["Bosses",81],"The Powerpuff Girls"],["zspr_bubbles","ocarina",4,[["Luck",0.26],["Cooldown",-0.04],["Might",0.1],["MaxHp",-15.0]],["Shop",6500],"The Powerpuff Girls"],["zspr_buttercup","hammer",4,[["Might",0.15],["DashCooldown",-0.2],["Growth",-0.15],["MaxHp",-5.0]],["Bosses",4],"The Powerpuff Girls"],["zspr_powerpuff_girl","bombs",4,[["Speed",0.4],["Luck",0.3],["MaxHp",5.0],["Growth",-0.2],["Might",-0.05]],["Level",42],"The Powerpuff Girls"],["zspr_homer","magic_powder",4,[["MaxHp",10.0],["Luck",0.3],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",1500],"The Simpsons"],["zspr_ned_flanders","sword",4,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Shop",8000],"The Simpsons"],["zspr_steamedhams","magic_powder",4,[["Luck",0.26],["Might",0.15],["Cooldown",0.15]],["Slain","arrghus"],"The Simpsons"],["zspr_branch","cane_of_somaria",4,[["Armor",4.0],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Shop",1000],"Trolls"],["zspr_poppy","sword",4,[["Area",0.1],["Growth",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",38],"Trolls"],["zspr_broccoli","bees",4,[["Speed",0.35],["Duration",0.35],["Area",-0.2]],["Shop",2000],""],["zspr_dark_panda","hookshot",4,[["Regen",0.3],["Magnet",0.4],["MaxHp",5.0],["DashCooldown",0.2],["Might",-0.15]],["Level",49],""],["zspr_eggplant","sword",4,[["Regen",0.3],["Cooldown",-0.04],["MaxHp",10.0],["Growth",-0.15],["Might",-0.1]],["Slain","crow"],""],["zspr_goose","ocarina",4,[["MoveSpeed",0.2],["Luck",0.26],["Armor",-2.0],["MaxHp",-10.0]],["Bosses",129],""],["zspr_hotdog","bees",4,[["Regen",0.3],["Armor",3.0],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Kills",98000],""],["zspr_ketchup","bombs",4,[["Luck",0.3],["Cooldown",-0.04],["MaxHp",5.0],["Might",-0.2]],["Bosses",4],""],["zspr_cat","sword",4,[["Area",0.1],["Duration",0.2],["Growth",-0.15],["MaxHp",-5.0]],["Shop",15000],""],["zspr_pug","bow",4,[["Duration",0.4],["Cooldown",-0.04],["Area",-0.2]],["Bosses",7],""],["asmongold","hammer",5,[["Growth",0.1],["Might",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Bosses",50],"Twitch"],["zspr_arcane","byrna",5,[["Growth",0.2],["Regen",0.3],["Might",-0.2]],["Bosses",139],""],["zspr_astronaut","bow",5,[["Luck",0.26],["Regen",0.2],["MaxHp",10.0],["Might",-0.2]],["Kills",2400],""],["zspr_bewp","cane_of_somaria",5,[["MoveSpeed",0.15],["Speed",0.4],["Cooldown",0.15]],["Shop",15000],""],["zspr_birb","sword",5,[["Armor",4.0],["Area",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",26],""],["zspr_carlsagan42","fire_rod",5,[["Cooldown",-0.04],["Luck",0.3],["MaxHp",5.0],["Speed",-0.2],["Might",-0.15]],["Slain","zazak"],""],["zspr_chibity","ice_rod",5,[["Might",0.1],["Armor",3.0],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",3000],""],["zspr_chrizzz","sword",5,[["Armor",3.0],["Magnet",0.32],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",20000],""],["zspr_cinna","fire_rod",5,[["Area",0.1],["Might",0.1],["Speed",-0.3],["MaxHp",-10.0]],["Level",24],""],["zspr_cursor","cane_of_somaria",5,[["Armor",4.0],["Luck",0.3],["Might",-0.2]],["Bosses",72],""],["zspr_d_owls","byrna",5,[["Armor",4.0],["DashCooldown",-0.25],["Luck",-0.3],["MaxHp",-10.0]],["Kills",74000],""],["zspr_darkswatchy","bees",5,[["Regen",0.2],["Cooldown",-0.03],["MaxHp",10.0],["Speed",-0.25],["Might",-0.15]],["Shop",4000],""],["zspr_deadrock","sword",5,[["Speed",0.4],["Growth",0.15],["Area",-0.2]],["Level",33],""],["zspr_drake","bombs",5,[["Duration",0.3],["Might",0.1],["Area",-0.2]],["Slain","armos_knight"],""],["zspr_emosaru","hookshot",5,[["Cooldown",-0.04],["Armor",2.0],["MaxHp",5.0],["Might",-0.2]],["Win","thieves_town"],""],["zspr_finny_bear","ice_rod",5,[["Cooldown",-0.04],["Luck",0.3],["MaxHp",5.0],["Speed",-0.2],["Might",-0.15]],["Level",45],""],["zspr_flavor_guy","sword",5,[["Duration",0.3],["DashCooldown",-0.25],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",51],""],["zspr_fish_floodgate","fire_rod",5,[["Might",0.1],["Duration",0.25],["DashCooldown",0.25],["MaxHp",-10.0]],["Bosses",28],""],["zspr_fujin","boomerang",5,[["Area",0.15],["Cooldown",-0.04],["MaxHp",-15.0]],["Kills",150000],""],["zspr_gamer","sword",5,[["DashCooldown",-0.3],["Luck",0.3],["MaxHp",5.0],["Area",-0.2]],["Shop",15000],""],["zspr_garomaster","bow",5,[["Regen",0.2],["Cooldown",-0.03],["MaxHp",10.0],["DashCooldown",0.2],["Might",-0.15]],["Slain","archer"],""],["zspr_gliitchwiitch","fire_rod",5,[["Speed",0.4],["Growth",0.15],["Might",-0.2]],["Bosses",31],""],["zspr_gobli","ice_rod",5,[["Growth",0.1],["Armor",3.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",30],""],["zspr_grandpoobear","magic_powder",5,[["Growth",0.2],["Regen",0.3],["Speed",-0.25],["MaxHp",-10.0]],["Win","hyrule_field"],""],["zspr_guiz","sword",5,[["MoveSpeed",0.2],["Luck",0.3],["Area",-0.2]],["Bosses",64],""],["zspr_hanna","sword",5,[["Area",0.1],["Duration",0.2],["Might",-0.2]],["Slain","popo"],""],["zspr_ibazly","ice_rod",5,[["Speed",0.35],["MoveSpeed",0.2],["Area",-0.2]],["Slain","lynel_king"],""],["zspr_jasp","bombs",5,[["Magnet",0.32],["Speed",0.25],["MaxHp",5.0],["Might",-0.2]],["Shop",10000],""],["zspr_jogurt","ice_rod",5,[["Regen",0.2],["DashCooldown",-0.2],["MaxHp",10.0],["Speed",-0.3],["Might",-0.15]],["Bosses",150],""],["zspr_king_gothalion","bees",5,[["MoveSpeed",0.2],["Might",0.05],["Growth",-0.15],["MaxHp",-5.0]],["Bosses",39],""],["zspr_kinu","cane_of_somaria",5,[["Cooldown",-0.04],["Luck",0.3],["MaxHp",5.0],["Might",-0.2]],["Kills",36000],""],["zspr_kore8","hookshot",5,[["MoveSpeed",0.2],["Luck",0.26],["Speed",-0.3],["MaxHp",-10.0]],["Bosses",22],""],["zspr_kriv","fire_rod",5,[["MoveSpeed",0.15],["Duration",0.2],["DashCooldown",0.2],["MaxHp",-10.0]],["Shop",20000],""],["zspr_lily","ice_rod",5,[["Area",0.1],["MoveSpeed",0.1],["Speed",-0.2],["MaxHp",-10.0]],["Shop",2000],""],["zspr_luna_maindo","byrna",5,[["Area",0.1],["DashCooldown",-0.3],["Cooldown",0.14]],["Slain","stalfos"],""],["zspr_maplequeen","hammer",5,[["Speed",0.4],["Regen",0.3],["MaxHp",5.0],["MoveSpeed",-0.1],["Might",-0.1]],["Slain","agahnim"],""],["zspr_matthias","boomerang",5,[["Luck",0.26],["Regen",0.2],["MaxHp",10.0],["DashCooldown",0.25],["Might",-0.15]],["Level",43],""],["zspr_mew","boomerang",5,[["Duration",0.3],["MoveSpeed",0.1],["Growth",-0.15],["MaxHp",-5.0]],["Win","pyramid"],""],["zspr_mike_jones","fire_rod",5,[["Regen",0.3],["Speed",0.4],["MaxHp",5.0],["MoveSpeed",-0.1],["Might",-0.1]],["Level",44],""],["zspr_mouse","sword",5,[["Magnet",0.32],["Luck",0.26],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","rope"],""],["zspr_ms_paintdog","bow",5,[["Armor",4.0],["Speed",0.35],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",5000],""],["zspr_neosad","bow",5,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Slain","vitreous"],""],["zspr_nia","byrna",5,[["MoveSpeed",0.1],["Area",0.1],["Luck",-0.25],["MaxHp",-10.0]],["Win","dark_palace"],""],["zspr_quadbanger","bees",5,[["Might",0.15],["Cooldown",-0.04],["Area",-0.2]],["Win","pyramid"],""],["zspr_remeer","cane_of_somaria",5,[["Armor",4.0],["Regen",0.2],["MaxHp",5.0],["Area",-0.2]],["Shop",1500],""],["zspr_remus_ruldufus_black","sword",5,[["Duration",0.3],["Growth",0.1],["Area",-0.2]],["Slain","lynel"],""],["zspr_scholar","fire_rod",5,[["Cooldown",-0.03],["Armor",3.0],["MaxHp",5.0],["DashCooldown",0.25],["Might",-0.15]],["Win","lost_woods"],""],["zspr_sevens1ns","ice_rod",5,[["Area",0.15],["Cooldown",-0.03],["Might",-0.2]],["Kills",2100],""],["zspr_shadowsaku","bees",5,[["Might",0.1],["Duration",0.25],["Speed",-0.3],["MaxHp",-10.0]],["Win","thieves_town"],""],["zspr_sighn_waive","fire_rod",5,[["Magnet",0.32],["Speed",0.25],["MaxHp",5.0],["Might",-0.2]],["Level",56],""],["zspr_skunk","magic_powder",5,[["Area",0.1],["Duration",0.2],["Luck",-0.3],["MaxHp",-10.0]],["Shop",12500],""],["zspr_snes_controller","cane_of_somaria",5,[["MoveSpeed",0.15],["Armor",3.0],["Area",-0.2]],["Kills",3200],""],["zspr_sodacan","cane_of_somaria",5,[["Might",0.15],["Regen",0.3],["Luck",-0.2],["MaxHp",-10.0]],["Shop",3000],""],["zspr_squirrel","bees",5,[["Speed",0.35],["Duration",0.3],["Growth",-0.15],["MaxHp",-5.0]],["Kills",1000],""],["zspr_stick_man","bees",5,[["MoveSpeed",0.15],["Magnet",0.32],["Growth",-0.15],["MaxHp",-5.0]],["Bosses",7],""],["zspr_swatchy","byrna",5,[["Armor",4.0],["Area",0.05],["Speed",-0.25],["MaxHp",-10.0]],["Win","thieves_town"],""],["zspr_tasbot","bow",5,[["Regen",0.3],["Growth",0.2],["DashCooldown",0.2],["MaxHp",-10.0]],["Shop",20000],""],["zspr_teatime","cane_of_somaria",5,[["Magnet",0.32],["Might",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Bosses",5],""],["zspr_tgh","sword",5,[["Regen",0.3],["Speed",0.4],["MaxHp",5.0],["Luck",-0.2],["Might",-0.15]],["Shop",8000],""],["zspr_professor","sword",5,[["Luck",0.26],["Area",0.15],["DashCooldown",0.3],["MaxHp",-10.0]],["Shop",1000],""],["zspr_thinkdorm","bow",5,[["Armor",4.0],["Speed",0.35],["Might",-0.2]],["Kills",12000],""],["zspr_thomcrow","byrna",5,[["Growth",0.1],["Area",0.1],["Speed",-0.25],["MaxHp",-10.0]],["Shop",1000],""],["zspr_two_faced","bees",5,[["Luck",0.26],["Duration",0.35],["Might",-0.2]],["Win","hyrule_castle"],""],["zspr_vera","cane_of_somaria",5,[["Regen",0.2],["MoveSpeed",0.15],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Kills",3700],""],["zspr_zandra","sword",5,[["Speed",0.4],["DashCooldown",-0.2],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Shop",12500],""],["zspr_zebraunicorn","ice_rod",5,[["Growth",0.25],["Regen",0.2],["Area",-0.2]],["Kills",1800],""],["zspr_zeck","bombs",5,[["Regen",0.3],["Duration",0.25],["MaxHp",5.0],["DashCooldown",0.2],["Might",-0.15]],["Shop",8000],""]],"loop":[3.561219,28.176],"vt":"5f391825","vc":"efc2db0c"};
  const page = document.documentElement, calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
  page.classList.add('wait');

  // el('a.btn gold', { href }, enfants...) : un enfant est un texte, un element ou rien
  function el(tag, props, ...kids) {
    const [name, ...cls] = tag.split('.'), e = document.createElement(name);
    if (cls.length) e.className = cls.join(' ');
    for (const [k, v] of Object.entries(props || {})) {
      if (v === undefined || v === null || v === false) continue;
      if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
      else if (k.startsWith('--')) e.style.setProperty(k, v);
      else e.setAttribute(k, v === true ? '' : v);
    }
    e.append(...kids.flat(3).filter((k) => k !== null && k !== undefined && k !== false));
    return e;
  }
  const ic = (n) => el('i.ic.i-' + n, { 'aria-hidden': 'true' }), it = (n, title) => el('i.it.it-' + n, title ? { title, role: 'img', 'aria-label': title } : { 'aria-hidden': 'true' });
  // les reponses du serveur servent une minute, les fichiers du site toute la visite
  const fetched = new Map();
  function get(url, json) {
    const old = fetched.get(url);
    if (old && (!url.startsWith('/api/') || Date.now() - old.at < 60000)) return old;
    const p = fetch(url).then((r) => { if (!r.ok) throw new Error(r.status); return json ? r.json() : r.text(); });
    p.at = Date.now();
    p.catch(() => fetched.delete(url));
    fetched.set(url, p);
    return p;
  }
  const keep = { get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }, set(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* mode prive */ } } };

  // ---------------------------------------------------------------- paysage anime, dans un fil a part si le navigateur sait faire : la page reste fluide
  const decor = (() => {
    // hauteur sans la barre d'adresse des telephones (100lvh) : le paysage ne change pas de taille quand elle se cache
    const cv = $('#sky'), name = location.hash.slice(1).split('/')[0], tall = el('i'), view = () => [innerWidth, Math.max(innerHeight, tall.offsetHeight)];
    tall.style.cssText = 'position:fixed;top:0;height:100lvh;visibility:hidden;pointer-events:none';
    document.body.append(tall);
    const first = [name || 'game', calm, ...view()];
    let seen = String(view());
    let tell, held = [];
    if (cv.transferControlToOffscreen && window.Worker) {
      const w = new Worker('scene.js?v=4b8ea019'), off = cv.transferControlToOffscreen();
      w.onmessage = (e) => { cv.style.width = e.data[0] + 'px'; cv.style.height = e.data[1] + 'px'; };
      w.postMessage(['start', off, ...first], [off]);
      tell = (...m) => w.postMessage(m);
    } else {
      const s = el('script', { src: 'scene.js?v=4b8ea019' });
      tell = (...m) => held.push(m);
      s.onload = () => { Decor.start(cv, ...first); tell = (f, ...a) => Decor[f](...a); held.forEach((m) => tell(...m)); };
      document.head.append(s);
    }
    let resized = 0, moved = 0;
    addEventListener('resize', () => { clearTimeout(resized); resized = setTimeout(() => { if (seen !== (seen = String(view()))) tell('size', ...view()); }, 150); });
    addEventListener('pointermove', (e) => { if (e.timeStamp - moved > 40) { moved = e.timeStamp; tell('mouse', e.clientX / innerWidth * 2 - 1, e.clientY / innerHeight * 2 - 1); } }, { passive: true });
    document.addEventListener('visibilitychange', () => tell('pause', document.hidden));
    let over = 0;
    for (const a of $$('.tabs a')) {
      a.addEventListener('pointerenter', () => { over = setTimeout(() => tell('warm', a.hash.slice(1)), 90); });
      a.addEventListener('pointerleave', () => clearTimeout(over));
    }
    return (...m) => tell(...m);
  })();

  // ---------------------------------------------------------------- langue
  let T = null, lang = 'en';
  const say = (k, v = {}) => T.b[k].replace(/\{(\w+)\}/g, (m, x) => (x in v ? v[x] : m));
  const num = (n) => Number(n).toLocaleString(lang);
  function wanted() {
    const s = keep.get('lang');
    if (D.langs.includes(s)) return s;
    return (navigator.languages || [navigator.language || 'en']).map((l) => String(l).slice(0, 2).toLowerCase()).find((l) => D.langs.includes(l)) || 'en';
  }
  async function speak(code) {
    try { T = await get(`i18n/${code}.json?v=${D.vt}`, true); } catch (e) { if (code !== 'en') return speak('en'); throw e; }
    lang = code;
    page.lang = code;
    $('#lang').value = code;
    for (const e of $$('[data-i]')) { const v = T.t[e.dataset.i]; if (v !== undefined) e.innerHTML = v; }
    for (const a of $$('.slots [data-w]')) $('span', a).textContent = T.w[a.dataset.w][0];
    for (const b of $$('.book')) b.classList.toggle('mine', b.lang === code);
    for (const t of $$('.sys .tag')) t.textContent = T.t.yours;
    $('#hero-find').setAttribute('placeholder', T.t.search);
    music.label();
    page.classList.remove('wait');
    route(true);
  }
  $('#lang').addEventListener('change', (e) => { keep.set('lang', e.target.value); speak(e.target.value); });

  // ---------------------------------------------------------------- musique : douce, au premier geste du visiteur (regle des navigateurs)
  const music = (() => {
    const b = $('#music'), VOL = 0.16;
    let on = keep.get('music') !== 'off', cx = null, gain = null, src = null, hush = false;
    async function start() {
      if (cx) return;
      cx = new (window.AudioContext || window.webkitAudioContext)();
      gain = cx.createGain(); gain.gain.value = 0; gain.connect(cx.destination);
      const kinds = document.createElement('audio').canPlayType('audio/ogg; codecs="vorbis"') ? ['ogg', 'm4a'] : ['m4a', 'ogg'];
      for (const k of kinds) {
        try {
          const data = await (await fetch(`music/fairy.${k}?v=${D.vt}`)).arrayBuffer();
          const sound = await new Promise((ok, no) => cx.decodeAudioData(data, ok, no));
          src = cx.createBufferSource();
          src.buffer = sound; src.loop = true; [src.loopStart, src.loopEnd] = D.loop;
          src.connect(gain); src.start();
          return fade();
        } catch (e) { /* format suivant */ }
      }
    }
    function fade() {
      if (!src) return;
      const go = on && !hush && !document.hidden, t = cx.currentTime;
      gain.gain.cancelScheduledValues(t);
      gain.gain.setValueAtTime(gain.gain.value, t);
      gain.gain.linearRampToValueAtTime(go ? VOL : 0, t + (go ? 1.6 : 0.4));
      clearTimeout(fade.wait);
      if (go) cx.resume(); else fade.wait = setTimeout(() => { if (!on || hush || document.hidden) cx.suspend(); }, 500);
    }
    function label() {
      const s = T ? T.b[on ? 'music_on' : 'music_off'] : '';
      b.title = s; b.setAttribute('aria-label', s); b.setAttribute('aria-pressed', on);
      b.firstElementChild.className = 'ic i-' + (on ? 'note' : 'mute');
    }
    // sur un iPhone, le son n'est permis qu'au doigt releve : on redemande a chaque geste, jusqu'a ce qu'il joue
    const GESTURES = ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown'], enough = () => GESTURES.forEach((n) => removeEventListener(n, first));
    function first(e) {
      if (e.target.closest && e.target.closest('#music')) return; // le bouton s'en charge
      if (!on) return enough();
      start();
      cx.resume().then(() => { if (cx.state === 'running') enough(); }, () => {});
    }
    GESTURES.forEach((n) => addEventListener(n, first, { passive: true }));
    document.addEventListener('visibilitychange', fade);
    b.addEventListener('click', () => {
      if (!(on && !cx)) on = !on; // premier geste sur le bouton : la musique, attendue, commence
      keep.set('music', on ? 'on' : 'off');
      if (on) start();
      fade(); label();
    });
    label();
    return { label, hush(v) { hush = v; fade(); } };
  })();

  // ---------------------------------------------------------------- onglets
  const TABS = $$('main > .tab').map((s) => s.id);
  // adresses d'avant la 1.5.1
  const MOVED = { comm: 'get', world: 'scores/world', 'dl-h': 'scores', 'hs-h': 'scores/history', 'md-h': 'scores/hall', 'lg-h': 'scores/hall', archive: 'scores/archive' };
  let tab = 'game';
  function route(again) {
    let h = location.hash.slice(1);
    try { h = decodeURIComponent(h); } catch (e) { /* adresse abimee : prise telle quelle */ }
    if (h === 'main') return;
    const jump = h === 'comm' && '#comm';
    h = MOVED[h] || h;
    let [name, ...rest] = h.split('/');
    if (!TABS.includes(name)) [name, rest] = ['game', []];
    const moved = name !== tab;
    tab = name;
    for (const s of TABS) $('#' + s).hidden = s !== tab;
    for (const a of $$('.tabs a')) { if (a.hash === '#' + tab) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current'); }
    document.body.dataset.tab = tab;
    document.title = tab === 'game' ? 'A Survivor to the Past' : `${$('.tabs a[aria-current] span').textContent} - A Survivor to the Past`;
    if (moved) { decor('show', tab); cut(); if (!jump) scrollTo(0, 0); }
    weapons.stop(tab); fusions.stop(tab);
    if (tab === 'game') overture();
    const open = { weapons: weapons.open, fusions: fusions.open, chars: chars.open, scores: scores.open, log: openLog }[tab];
    if (open && T) open(rest, again === true);
    if (jump) $(jump).scrollIntoView();
  }
  addEventListener('hashchange', route);

  async function openLog() {
    const box = $('#log-list'), code = lang;
    if (box.dataset.lang === code) return;
    try { box.innerHTML = await get(`i18n/${code}-log.html?v=${D.vt}`); box.dataset.lang = code; } catch (e) { box.textContent = say('failed'); }
  }

  // choisir une arme ou un personnage change l'adresse, sans remplir l'historique du navigateur
  document.addEventListener('click', (e) => {
    const a = e.target.closest('.slots a, .grid a');
    if (!a || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    history.replaceState(null, '', a.hash);
    route();
  });
  // fleches : d'une case a sa voisine ; gauche et droite marchent meme sans etre dans la grille
  document.addEventListener('keydown', (e) => {
    const way = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key], at = document.activeElement || document.body;
    if (!way || e.altKey || e.ctrlKey || e.metaKey || at.matches('input, select, video')) return;
    const from = at.closest('.slots a, .grid a, .stages a') || (way[0] && $(`#${tab} :is(.slots, .grid) [aria-current]`));
    if (!from) return;
    const box = from.closest('.slots, .grid, .stages'), a = from.getBoundingClientRect(), mid = (r) => [r.left + r.width / 2, r.top + r.height / 2], [x, y] = mid(a);
    let best = null, score = 1e9;
    for (const l of $$('a', box)) {
      if (l === from) continue;
      const [u, v] = mid(l.getBoundingClientRect()), along = (u - x) * way[0] + (v - y) * way[1], off = Math.abs((u - x) * way[1]) + Math.abs((v - y) * way[0]);
      if (along > 4 && along + off * 3 < score) [best, score] = [l, along + off * 3];
    }
    if (best) { e.preventDefault(); best.focus(); if (!box.classList.contains('stages')) best.click(); }
  });

  // ---------------------------------------------------------------- armes et fusions : clip, zones touchees, fiche
  const mix = Object.fromEntries(D.fusions.map(([f, w, i]) => [f, { w, i }]));
  // un clip = un fichier entier, garde en memoire : le serveur ne sert pas les morceaux que Safari demande pour lire une video
  const reels = new Map();
  function reel(name) {
    if (!reels.has(name)) {
      const p = fetch(`clips/${name}.mp4?v=${D.vc}`).then((r) => { if (!r.ok) throw new Error(r.status); return r.blob(); }).then((b) => URL.createObjectURL(b));
      p.catch(() => reels.delete(name));
      reels.set(name, p);
      if (reels.size > 12) { const [old, u] = reels.entries().next().value; reels.delete(old); u.then(URL.revokeObjectURL, () => {}); }
    }
    return reels.get(name);
  }
  function arsenal(kind) {
    const box = $(`[data-kind=${kind}]`), video = $('video', box), sheet = $('.sheet', box), first = kind === 'weapons' ? D.base[0] : D.fusions[0][0];
    const veil = el('canvas', { width: 480, height: 270, hidden: true }), g = veil.getContext('2d'), wait = el('i.sand', { hidden: true, 'aria-hidden': 'true' });
    const tiny = el('canvas', { width: 480, height: 270 }), tg = tiny.getContext('2d');
    let id = '', zones = keep.get('zones') !== 'off', turn = 0, typing = 0;
    video.parentElement.append(veil, wait);
    video.addEventListener('playing', () => { veil.hidden = true; wait.hidden = true; });

    // effet mosaique de l'epoque : l'image se change en gros carres, puis revient
    function mosaic(image, from, to, ms, then) {
      const t0 = performance.now(), mine = ++mosaic.n;
      veil.hidden = false;
      (function step(now) {
        if (mine !== mosaic.n) return;
        const k = Math.min(1, Math.max(0, (now - t0) / ms)), s = Math.max(1, Math.round(from + (to - from) * k)), w = Math.ceil(480 / s), h = Math.ceil(270 / s);
        tg.drawImage(image, 0, 0, w, h);
        g.imageSmoothingEnabled = false;
        g.drawImage(tiny, 0, 0, w, h, 0, 0, w * s, h * s);
        if (k < 1) requestAnimationFrame(step); else then();
      })(t0);
    }
    mosaic.n = 0;
    const picture = (src) => new Promise((ok) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => ok(null); i.src = src; });

    const film = (w) => w + (zones ? '-zones' : '');
    async function clip(at) {
      const mine = ++turn;
      let url;
      wait.hidden = false;
      try { url = await reel(film(id)); } catch (e) { if (mine === turn) wait.hidden = true; return; }
      if (mine !== turn || tab !== kind) return;
      video.src = url;
      if (at) video.addEventListener('loadedmetadata', () => { video.currentTime = Math.min(at, video.duration - 0.1); }, { once: true });
      if (calm) { video.controls = true; veil.hidden = wait.hidden = true; } else video.play().catch(() => { video.controls = true; veil.hidden = wait.hidden = true; });
    }
    function type(p, text) {
      const mine = ++typing, a = el('span', null, calm ? text : ''), b = el('span', { 'aria-hidden': 'true' }, calm ? '' : text), t0 = performance.now();
      p.setAttribute('aria-label', text);
      p.replaceChildren(a, b);
      if (calm) return;
      (function step(now) {
        if (mine !== typing) return;
        const n = Math.min(text.length, Math.floor((now - t0) / 13));
        a.textContent = text.slice(0, n); b.textContent = text.slice(n);
        if (n < text.length) requestAnimationFrame(step);
      })(t0);
    }
    function card() {
      const [name, about] = T.w[id], parts = [], up = kind === 'weapons' ? D.fusions.filter((f) => f[1] === id) : [];
      const link = (w) => el('a', { href: `#${mix[w] ? 'fusions' : 'weapons'}/${w}` }, it(w), el('span.gm', null, T.w[w][0]));
      if (kind === 'fusions') {
        const { w, i } = mix[id];
        parts.push(el('div.merge', { 'aria-hidden': 'true' }, it(w), it(i), it(id)));
        parts.push(el('div.mix', null, el('span', null, say('of')), el('div', null, link(w)), el('div', null, it(i), el('span.gm', null, T.i[i]))));
      }
      for (const [f, , i] of up) parts.push(el('div.mix', null, el('span', null, say('fuse')), el('div', null, it(i), el('span.gm', null, T.i[i])), link(f)));
      const p = el('p.say.gm'), box = el('input', { type: 'checkbox', checked: zones });
      box.addEventListener('change', () => {
        zones = box.checked; keep.set('zones', zones ? 'on' : 'off');
        const at = video.currentTime;
        if (video.readyState > 1) { g.imageSmoothingEnabled = true; g.drawImage(video, 0, 0, 480, 270); mosaic.n++; veil.hidden = false; }
        clip(at);
      });
      sheet.replaceChildren(
        el('header', null, el('span.slot', null, it(id)), el('h3.gm', null, name)), p, ...parts,
        D.locks[id] ? el('p.lock', null, ic('lock'), el('span', null, say('locked', { a: T.foes[D.locks[id]] }))) : null || '',
        el('label.switch', null, box, el('i.box'), ic('zone'), el('span', null, say('zones'))));
      type(p, about);
    }
    async function open([want], again) {
      const next = T.w[want] && (kind === 'fusions') === !!mix[want] ? want : id || first;
      if (next === id && !again) return resume();
      const same = next === id;
      id = next;
      for (const a of $$('[data-w]', box)) { if (a.dataset.w === id) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); }
      const strip = $('.slots', box), on = $('[aria-current]', strip);
      strip.scrollLeft = on.offsetLeft - (strip.clientWidth - on.offsetWidth) / 2; // telephone : une seule rangee
      if (video.getBoundingClientRect().bottom < 200) box.scrollIntoView({ behavior: calm ? 'auto' : 'smooth' }); // choisi dans les recettes, plus bas
      card();
      if (same && video.src) return resume();
      const mine = ++turn, cover = `clips/${id}.webp?v=${D.vc}`, next2 = picture(cover);
      reel(film(id)).catch(() => {});
      const shown = video.readyState > 1;
      video.pause();
      if (!calm && shown) await new Promise((ok) => mosaic(video, 1, 30, 170, ok));
      const i = await next2;
      if (mine !== turn) return;
      video.removeAttribute('src'); video.load(); video.poster = cover;
      if (i && !calm && shown) mosaic(i, 30, 1, 210, () => { veil.hidden = true; });
      clip(0);
    }
    // l'arme sous la souris est chargee un peu avant le clic
    let over = 0;
    for (const a of $$('[data-w]', box)) {
      a.addEventListener('pointerenter', (e) => { if (e.pointerType === 'mouse') over = setTimeout(() => reel(film(a.dataset.w)).catch(() => {}), 160); });
      a.addEventListener('pointerleave', () => clearTimeout(over));
    }
    function resume() { if (video.src && !calm) video.play().catch(() => {}); else if (!video.src && id) clip(0); }
    return { open, stop(now) { if (now !== kind) { video.pause(); turn++; } } };
  }
  const weapons = arsenal('weapons'), fusions = arsenal('fusions');

  // ---------------------------------------------------------------- personnages
  const place = new Map(D.order.map((h, i) => [h[0], i]));
  function who(id, walk) {
    const i = place.get(id);
    if (i === undefined) return el('i.who.none', { 'aria-hidden': 'true' });
    return el('i.who' + (walk ? '.walk' : ''), { 'aria-hidden': 'true', '--x': i % 20, '--y': Math.floor(i / 20), '--wx': i % 10, '--wy': Math.floor(i / 10) });
  }
  const heroName = (id) => String(id).split(',').map((c) => T.chars[c] || c).join(' + ');
  const plain = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  const chars = (() => {
    const grid = $('#hero-grid'), card = $('#hero-card'), find = $('#hero-find'), groups = $('#hero-groups'), none = $('#hero-none');
    let id = '', group = -1, cells = [];
    // « +10 % Puissance » ; coeurs : 10 points de vie chacun
    function stat([k, v]) {
      const good = k === 'Cooldown' || k === 'DashCooldown' ? v < 0 : v > 0, s = v < 0 ? '\u2212' : '+', a = Math.abs(v);
      const t = k === 'MaxHp' ? num(a / 10) : k === 'Armor' || k === 'Amount' ? num(a) : k === 'Regen' ? num(a) : num(Math.round(a * 1000) / 10) + ' %';
      return el('li.' + k + (good ? '' : '.bad'), null, el('b', null, s + t), T.stats[k]);
    }
    function unlock(u) {
      if (!u) return null;
      const v = u[0] === 'Win' ? { s: T.maps[u[1]] } : u[0] === 'Slain' ? { s: T.foes[u[1]] } : { n: num(u[1] || 0) };
      return el('p.lock', null, ic(u[0] === 'Shop' || u[0] === 'Late' ? 'chest' : 'lock'), el('span', null, say(u[0], v)));
    }
    function show() {
      const [, arm, g, stats, u] = D.order[place.get(id)];
      card.replaceChildren(el('div.pop', null,
        el('div.plinth', null, who(id, true)), el('h3', null, T.chars[id]), el('p.uni', null, T.about[id] || T.groups[g]),
        el('a.arm', { href: '#weapons/' + arm }, el('span.slot', null, it(arm)), el('span', null, el('small', null, say('weapon')), el('b.gm', null, T.w[arm][0]))),
        el('ul.stats', null, stats.map(stat)), unlock(u)));
      for (const c of cells) { if (c.dataset.c === id) c.setAttribute('aria-current', 'true'); else c.removeAttribute('aria-current'); }
    }
    function sift() {
      const q = plain(find.value.trim());
      let n = 0;
      cells.forEach((c, i) => {
        const h = D.order[i], ok = (group < 0 || h[2] === group) && (!q || plain(T.chars[h[0]]).includes(q) || plain(h[5]).includes(q));
        c.hidden = !ok; n += ok;
      });
      none.hidden = n > 0; none.textContent = say('none');
      for (const b of $$('button', groups)) b.setAttribute('aria-pressed', +b.dataset.g === group);
    }
    find.addEventListener('input', sift);
    find.addEventListener('keydown', (e) => { if (e.key === 'Enter') { const c = cells.find((x) => !x.hidden); if (c) location.hash = c.hash; } });
    function open([want], again) {
      if (!cells.length) {
        cells = D.order.map((h) => el('a', { href: '#chars/' + h[0], 'data-c': h[0] }, who(h[0])));
        grid.replaceChildren(...cells);
      }
      if (again || !groups.children.length) {
        cells.forEach((c) => { c.title = T.chars[c.dataset.c]; c.setAttribute('aria-label', c.title); });
        groups.replaceChildren(...[say('every'), ...T.groups].map((n, i) => el('button', { type: 'button', 'data-g': i - 1, onclick: () => { group = i - 1; sift(); } }, n)));
        sift();
      }
      const next = place.has(want) ? want : id || D.order[0][0];
      if (next === id && !again) return;
      const asked = !id && place.has(want);
      id = next;
      show();
      if (asked) { const c = cells[place.get(id)]; grid.scrollTop = c.offsetTop - grid.offsetTop - 160; }
    }
    return { open };
  })();

  // ---------------------------------------------------------------- classements
  const scores = (() => {
    const box = $('#boards');
    let view = '', args = [], tick = 0, turn = 0;
    const note = (t) => el('p.win.note', null, t);
    const thumb = (m, cls) => el('img' + (cls || ''), { src: D.curtain.includes(m) ? 'img/curtain.png?v=63588d39' : `img/stage/${m}.webp?v=${D.vt}`, alt: '', loading: 'lazy' });
    const clock = (t) => { t = Math.floor(t); return Math.floor(t / 60) + ':' + String(t % 60).padStart(2, '0'); };
    // Boss Rush : pas de score, un temps (une heure moins les points, en centiemes)
    const rush = (s) => { const c = 360000 - s; return `${Math.floor(c / 6000)}:${String(Math.floor(c / 100) % 60).padStart(2, '0')}.${String(c % 100).padStart(2, '0')}`; };
    const points = (map, s) => (map === 'boss_rush' ? rush(s) : num(s));
    const date = (day) => new Date(day * 864e5).toLocaleDateString(lang, { timeZone: 'UTC', year: 'numeric', month: 'long', day: 'numeric' });

    // pseudo dans la couleur de son titre ; titres 4 a 8 : cadre dore ; prestige : une Triforce qui se remplit
    function name(e) {
      const title = e.title & 15, p = Math.min(e.title >> 4, 3), n = el('b' + (title > 3 ? '.frame.f' + Math.min(title - 3, 5) : title ? '.t' + title : ''), null, e.name), o = el('span.nm', null, n);
      if (p > 0) {
        const tri = (x, y, on) => `<path d="M${x} ${y}l4 7h-8z" fill="${on ? '#ffd23c' : '#5c5868'}"/>`, s = el('span.tri' + (p > 2 ? '.full' : ''));
        s.innerHTML = `<svg width="26" height="23" viewBox="0 0 17 15" role="img" aria-label="Prestige ${p}">${tri(8.5, 0, p > 2)}${tri(4, 8, true)}${tri(13, 8, p > 1)}</svg>`;
        o.append(s);
      }
      return o;
    }
    const first = (c) => String(c).split(',')[0];
    function podium(list, map) {
      if (!list.length) return null;
      return el('div.podium', null, list.slice(0, 3).map((e, i) => el('div.s' + (i + 1), null, who(first(e.character), true), el('div.box', null, ic(['gold', 'silver', 'bronze'][i]), name(e), el('div', null, points(map, e.score))))));
    }
    function kit(e) {
      const b = e.build, group = (list, of) => (list && list.length ? el('div', null, list.map((x) => { const k = Array.isArray(x) ? x[0] : x; return of[k] ? it(k, Array.isArray(of[k]) ? of[k][0] : of[k]) : null; })) : null);
      return el('div.kit', null, b && [group(b.weapons, T.w), group(b.items, T.i), group(b.relics, T.r)], group(e.seals, T.s),
        el('span.hero-n', null, heroName(e.character)), el('span', null, [T.diffs[e.difficulty], clock(e.time)].filter(Boolean).join(' - ')));
    }
    // tableau : 10 lignes, puis toutes ; « + » ouvre l'equipement
    function board(list, map, diff, top) {
      const body = el('tbody'), more = el('div.more-b');
      function rows(all) {
        body.replaceChildren(...list.slice(0, all ? list.length : 10).flatMap((e) => {
          const plus = el('button.plus', { type: 'button', 'aria-expanded': 'false', 'aria-label': say('gear'), title: say('gear') }, '+');
          const tr = el(`tr.${e.won ? 'won' : 'lost'}.r${e.rank}`, null,
            el('td', null, e.rank), el('td.mid', null, who(first(e.character))), el('td.wide', null, name(e)),
            diff && [el('td.hero-n.opt.mid', null, heroName(e.character)), el('td.opt.mid', null, el('small', null, T.diffs[e.difficulty] || ''))], el('td.num.opt.mid', null, el('small', null, num(e.kills)), ' ', ic('skull')),
            el('td.num.pts', null, points(map, e.score)), el('td', null, plus));
          let open = null;
          const flip = () => {
            if (open) { open.remove(); open = null; } else { open = el('tr.more', null, el('td', { colspan: 8 }, kit(e))); tr.after(open); }
            plus.textContent = open ? '\u2212' : '+'; plus.setAttribute('aria-expanded', !!open); tr.classList.toggle('open', !!open);
          };
          tr.addEventListener('click', flip);
          return tr;
        }));
        more.replaceChildren(all || list.length <= 10 ? (top && list.length >= 100 && list.length < 500 ? el('button.btn', { type: 'button', onclick: top }, 'Top 500') : '')
          : el('button.btn', { type: 'button', onclick: () => rows(true) }, say('all', { x: list.length })));
      }
      rows(list.length > 100);
      return [el('table.rank' + (diff ? '.world' : ''), null, body), more];
    }
    // tableau de medailles : 10 lignes, puis toutes
    function medals(list, none) {
      if (!list.length) return note(say(none));
      const body = el('tbody'), more = el('div.more-b');
      function rows(all) {
        body.replaceChildren(...list.slice(0, all ? list.length : 10).map((e) => el('tr.r' + e.rank, null, el('td', null, e.rank), el('td.wide', null, name(e)),
          ['gold', 'silver', 'bronze'].map((m) => el('td.num', null, ic(m), num(e[m]))))));
        more.replaceChildren(all || list.length <= 10 ? '' : el('button.btn', { type: 'button', onclick: () => rows(true) }, say('all', { x: list.length })));
      }
      rows(false);
      return [el('table.rank.medals', null, body), more];
    }
    const hall = (h, icon, about, list, none) => el('div.win', null, el('h2', null, ic(icon), h), about && el('p.note', null, about), medals(list, none));

    const VIEWS = {
      async daily() {
        const asked = get('/api/daily', true), d = await asked, left = el('span');
        const beat = () => {
          const s = Math.max(0, Math.round(d.ends - (Date.now() - asked.at) / 1000)), z = (n) => String(n).padStart(2, '0');
          left.textContent = say('ends', { t: `${z(Math.floor(s / 3600))}:${z(Math.floor(s / 60) % 60)}:${z(s % 60)}` });
          if (!s) { clearInterval(tick); tick = setTimeout(() => view === 'daily' && open(['daily'], true), 5000); }
        };
        clearInterval(tick); tick = setInterval(beat, 1000); beat();
        return [el('div.win.today', null, thumb(d.map),
          el('div', null, el('h3', null, T.maps[d.map] || d.map), el('p', null, el('span.gm', null, heroName(d.character)), ' - ', T.diffs[d.difficulty]),
            el('p.seals', null, say('seals'), d.seals.map((s) => T.s[s] && it(s, T.s[s].join(' : ')))), el('p.count', null, ic('clock'), left)), who(d.character, true)),
        d.scores.length ? [podium(d.scores, d.map), el('div.win', null, board(d.scores, d.map, false))] : note(say('none_yet'))];
      },
      async world(map, players) {
        players = /^[1-4]$/.test(players) ? players : '1';
        const old = view === 'archive', root = old ? '#scores/archive' : '#scores/world', file = old && await get('archive.json', true);
        if (!D.maps.includes(map)) {
          const tops = old ? { stages: Object.fromEntries(D.maps.map((m) => [m, file.boards[m + '|1']])) } : await get('/api/tops?players=1', true);
          return el('div.stages', null, D.maps.filter((m) => !old || file.boards[m + '|1']).map((m) => {
            const e = (tops.stages[m] || [])[0];
            return el('a.win', { href: `${root}/${m}` }, el('div.pic', null, thumb(m), e && el('em', null, points(m, e.score))), el('div.cap', null, el('h3', null, T.maps[m]), el('div.top', null, e ? [ic('crown'), name(e)] : '-')));
          }));
        }
        const list = async (top) => (old ? file.boards[`${map}|${players}`] || [] : (await get(`/api/scores?map=${map}&players=${players}${top ? '&top=500' : ''}`, true)).scores);
        const rows = await list(), body = el('div.win');
        const fill = (l) => body.replaceChildren(...[board(l, map, true, old ? null : async () => fill(await list(true)))].flat());
        if (rows.length) fill(rows);
        return [el('div.win.banner', null, thumb(map), el('div', null, el('h3', null, T.maps[map]),
          el('div.chips', null, ['1', '2', '3', '4'].map((n) => el('a', { href: `${root}/${map}/${n}`, 'aria-current': n === players && 'true' }, n === '1' ? say('solo') : say('coop', { n }))))),
        el('a.btn', { href: root }, '\u2190 ' + (old ? say('archive') : say('world')))),
        rows.length ? [podium(rows, map), body] : note(say(old ? 'empty' : 'none_yet'))];
      },
      async hall() {
        const [m, l] = await Promise.all([get('/api/daily/medals', true), get('/api/legends', true)]);
        return el('div.halls', null, hall(`${say('medals')} - ${say('daily')}`, 'cup', '', m.medals, 'medals_none'), hall(say('legends'), 'crown', say('legends_about'), l.legends, 'legends_none'));
      },
      async history() {
        const { days } = await get('/api/daily/history?days=all', true), grid = el('div.days'), more = el('div.more-b');
        const day = (d) => el('article.win.day', null, el('header', null, el('h3', null, T.maps[d.map] || d.map), el('p', null, date(d.day)), el('p', null, heroName(d.character))), who(d.character),
          el('ol', null, d.scores.slice(0, 3).map((e, i) => el('li', null, ic(['gold', 'silver', 'bronze'][i]), name(e), el('em', null, num(e.score))))));
        const fill = (n) => { grid.replaceChildren(...days.slice(0, n).map(day)); more.replaceChildren(days.length > n ? el('button.btn', { type: 'button', onclick: () => fill(days.length) }, say('all', { x: days.length })) : ''); };
        fill(9);
        return [grid, more];
      },
      // 1.5.0 : classements d'avant la 1.5.0, figes (make_archive.py)
      async archive(map, players) {
        const body = await VIEWS.world(map, players);
        if (D.maps.includes(map)) return body;
        const { legends } = await get('archive.json', true);
        return [el('h2.title', null, say('archive')), body, el('div.win.under', null, el('h2', null, ic('crown'), ' ', say('legends')), medals(legends, 'legends_none'))];
      },
    };
    async function open(rest, again) {
      const next = VIEWS[rest[0]] ? rest : ['daily'];
      if (!again && next.join('/') === [view, ...args].join('/')) return;
      [view, ...args] = next;
      clearInterval(tick);
      const mine = ++turn, chip = (v, icon, label) => el('a', { href: '#scores/' + v, 'aria-current': view === v && 'true' }, ic(icon), label);
      const nav = el('div.chips', null, chip('daily', 'star', say('daily')), chip('world', 'globe', say('world')), chip('hall', 'cup', say('medals')), chip('history', 'scroll', say('history')));
      const body = el('div', null, note(say('loading')));
      box.replaceChildren(nav, body, el('p.old', null, el('a', { href: view === 'archive' ? '#scores' : '#scores/archive' }, view === 'archive' ? T.t.nav_scores : say('archive'))));
      let out;
      try { out = await VIEWS[view](...args); } catch (e) { out = note(say('failed')); }
      if (mine === turn) body.replaceChildren(...[out].flat(3).filter(Boolean));
    }
    return { open };
  })();

  // ---------------------------------------------------------------- titre : son entree en scene, une fois, quand l'accueil s'affiche (style.css, « .logo.play »)
  let played = calm;
  function overture() {
    if (played) return;
    played = true;
    const logo = $('.logo'), sheet = new Image();
    logo.classList.add('play');
    const end = () => { logo.classList.remove('play'); for (const e of $$('.part', logo)) e.remove(); };
    sheet.onerror = end;
    sheet.onload = () => { logo.append(...['g1', 'g2', 'g3', 'word', 'line', 'blade'].map((c) => el('i.part.' + c, { 'aria-hidden': 'true' }))); setTimeout(end, 2100); };
    sheet.src = 'img/title_parts.png?v=1a4a73db';
  }

  // ---------------------------------------------------------------- petites choses
  // bande-annonce : rien n'est demande a YouTube avant le clic ; elle s'arrete quand on change d'onglet
  const trailer = $('#trailer');
  let film = null;
  trailer.addEventListener('click', (e) => {
    if (e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    film = el('div.film', null, el('iframe', { src: `https://www.youtube-nocookie.com/embed/${trailer.dataset.id}?autoplay=1`, title: 'A Survivor to the Past - Trailer', allow: 'autoplay; encrypted-media; picture-in-picture; fullscreen', referrerpolicy: 'strict-origin-when-cross-origin' }));
    trailer.after(film);
    trailer.hidden = true;
    music.hush(true);
  });
  function cut() {
    if (!film) return;
    film.remove(); film = null; trailer.hidden = false;
    music.hush(false);
  }
  // la horde de l'accueil s'anime quand elle est a l'ecran
  const live = $('.feat video');
  if (live && !calm && !(navigator.connection && navigator.connection.saveData)) new IntersectionObserver(async (es) => {
    if (!es[0].isIntersecting) return live.pause();
    try { if (!live.src) live.src = await reel('horde'); if (tab === 'game') await live.play(); live.hidden = false; } catch (e) { /* l'image reste */ }
  }, { threshold: 0.2 }).observe(live.parentElement);
  // l'appareil du visiteur en premier
  const ua = navigator.userAgent, mine = /android/i.test(ua) ? 'android' : /iphone|ipad/i.test(ua) || (/mac/i.test(ua) && navigator.maxTouchPoints > 1) ? 'web' : /windows/i.test(ua) ? 'windows' : /mac/i.test(ua) ? 'macos' : /linux/i.test(ua) ? 'linux' : '';
  const best = $(`.sys[data-sys="${mine}"]`);
  if (best) { best.classList.add('mine'); best.prepend(el('span.tag')); best.parentElement.prepend(best); }
  // compteurs de l'accueil
  if (!calm) new IntersectionObserver((es, o) => {
    if (!es[0].isIntersecting) return;
    o.disconnect();
    const t0 = performance.now();
    (function step(now) {
      const k = Math.min(1, Math.max(0, (now - t0) / 1100)), f = 1 - (1 - k) ** 3;
      for (const b of $$('.counts b')) b.textContent = Math.round(b.dataset.n * f);
      if (k < 1) requestAnimationFrame(step);
    })(t0);
  }).observe($('.counts'));

  setTimeout(() => page.classList.remove('wait'), 1500); // reseau lent : l'anglais, plutot que rien
  speak(wanted());
})();
