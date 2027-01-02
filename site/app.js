// Site du jeu (1.5.1) : langue, onglets, musique, armes et fusions, personnages, classements.
// DATA est rempli par research/tools/make_site.py ; les textes viennent de i18n/<langue>.json.
(() => {
  'use strict';
  const D = {"tough":{"diffs":[0.7,1.0,1.4,2.0],"seals":{"seal_might":1.3}},"langs":["en","fr","de","es","it","pt","ja"],"base":["sword","bow","boomerang","fire_rod","ice_rod","hammer","bombs","byrna","hookshot","magic_powder","cane_of_somaria","bees","slingshot","roc_feather","lantern","gust_jar","ocarina","din_fire","flute"],"fusions":[["combat_sword","sword","heart_container"],["master_sword","sword","mirror_shield"],["silver_bow","bow","quiver"],["magic_boomerang","boomerang","flippers"],["bombos","fire_rod","lamp"],["ether","ice_rod","half_magic"],["quake","hammer","power_glove"],["super_bomb","bombs","mirror_shield"],["powder_keg","bombs","bomb_bag"],["fairy_ring","byrna","magic_cape"],["longshot","hookshot","pegasus_boots"],["witch_powder","magic_powder","mushroom"],["great_somaria","cane_of_somaria","book_of_mudora"],["golden_bees","bees","bug_net"],["hyper_slingshot","slingshot","quiver"],["roc_cape","roc_feather","pegasus_boots"],["blue_lantern","lantern","half_magic"],["vaati_jar","gust_jar","magic_cape"],["ocarina_of_time","ocarina","book_of_mudora"],["din_wrath","din_fire","lamp"],["great_flight","flute","cucco"]],"locks":{"master_sword":"ganon","powder_keg":"arrghus","slingshot":"hinox","roc_feather":"lanmola","lantern":"helmasaur_king","gust_jar":"arrghus","ocarina":"moldorm","din_fire":"agahnim"},"maps":["hyrule_field","desert","death_mountain","hyrule_castle","dark_palace","swamp","lost_woods","thieves_town","ice_lake","pyramid","pyramid_wtf","boss_rush"],"curtain":["pyramid_wtf","boss_rush"],"order":[["link","sword",0,[["Might",0.1],["Armor",3.0],["Luck",-0.3],["MaxHp",-10.0]],null,"","series.link"],["link_oot","sword",0,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Win","hyrule_castle"],"","series.link"],["zspr_blacksmithlink","hammer",0,[["Might",0.15],["Armor",1.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Win","mc_melari_mine"],"","series.link"],["zspr_botw_link","bow",0,[["Might",0.15],["DashCooldown",-0.2],["Duration",-0.3],["MaxHp",-5.0]],["Win","swamp"],"","series.link"],["zspr_cdilink","sword",0,[["Speed",0.35],["Luck",0.26],["MaxHp",5.0],["DashCooldown",0.2],["Might",-0.15]],["Shop",1500],"","series.link"],["zspr_darklink_tunic","sword",0,[["Might",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Kills",42000],"","series.link"],["zspr_demonlink","ice_rod",0,[["Growth",0.15],["Magnet",0.32],["Area",-0.2]],["Level",15],"","series.link"],["zspr_fierce_deity_link","sword",0,[["Might",0.1],["Area",0.1],["MoveSpeed",-0.1],["MaxHp",-10.0]],["Kills",48000],"","series.link"],["zspr_foxlink","fire_rod",0,[["Luck",0.26],["Area",0.15],["Might",-0.2]],["Level",50],"","series.link"],["zspr_froglink","hookshot",0,[["Magnet",0.32],["Growth",0.15],["MaxHp",-15.0]],["Level",55],"","series.link"],["zspr_pridelink","boomerang",0,[["Cooldown",-0.03],["Armor",3.0],["MaxHp",5.0],["Area",-0.2]],["Kills",18000],"","series.link"],["zspr_gbc_link","sword",0,[["MoveSpeed",0.2],["Cooldown",-0.03],["Growth",-0.15],["MaxHp",-5.0]],["Slain","moldorm"],"","series.link"],["link_gothic","bombs",0,[["Might",0.15],["Luck",0.26],["MaxHp",-15.0]],["Slain","ganon"],"","series.link"],["zspr_linkhatcolor","ice_rod",0,[["MoveSpeed",0.15],["Duration",0.2],["DashCooldown",0.2],["MaxHp",-10.0]],["Bosses",15],"","series.link"],["zspr_headlesslink","ice_rod",0,[["Cooldown",-0.04],["Might",0.15],["Area",-0.2]],["Slain","blind"],"","series.link"],["zspr_invisibleman","byrna",0,[["Armor",3.0],["Growth",0.1],["Speed",-0.2],["MaxHp",-10.0]],["Kills",31000],"","series.link"],["link_fsa","sword",0,[["Cooldown",-0.04],["MaxHp",10.0],["Might",-0.2]],["Win","lost_woods"],"","series.link"],["link_awakening","magic_powder",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Win","ice_lake"],"","series.link"],["link_minish","boomerang",0,[["Luck",0.26],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","hyrule_field"],"","series.link"],["link_nes","bow",0,[["Cooldown",-0.04],["Speed",0.4],["MaxHp",5.0],["Might",-0.15],["Area",-0.05]],["Level",25],"","series.link"],["link_ooa","fire_rod",0,[["Area",0.1],["Duration",0.2],["Speed",-0.25],["MaxHp",-10.0]],["Win","death_mountain"],"","series.link"],["link_capless","bombs",0,[["Might",0.1],["Area",0.05],["Armor",1.0],["Cooldown",0.09],["MoveSpeed",-0.1]],["Kills",3000],"","series.link"],["deku_link","bees",0,[["Duration",0.3],["Magnet",0.32],["MaxHp",-15.0]],["Level",30],"","series.link"],["zspr_link_redrawn","magic_powder",0,[["Area",0.1],["Armor",3.0],["Might",-0.2]],["Shop",2000],"","series.link"],["zspr_mangalink","hammer",0,[["Might",0.15],["DashCooldown",-0.2],["Luck",-0.3],["MaxHp",-10.0]],["Shop",12500],"","series.link"],["zspr_minish_link","sword",0,[["Cooldown",-0.04],["Magnet",0.32],["MaxHp",5.0],["Might",-0.2]],["Slain","stalfos_knight"],"","series.link"],["zspr_modernlink","cane_of_somaria",0,[["Growth",0.15],["Magnet",0.32],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",15000],"","series.link"],["zspr_naturelink","sword",0,[["DashCooldown",-0.3],["Duration",0.35],["Area",-0.2]],["Shop",3000],"","series.link"],["zspr_negativelink","boomerang",0,[["Might",0.15],["Duration",0.1],["Growth",-0.15],["MaxHp",-5.0]],["Win","pyramid"],"","series.link"],["zspr_outlinelink","fire_rod",0,[["Speed",0.4],["Area",0.1],["Luck",-0.3],["MaxHp",-10.0]],["Slain","hinox"],"","series.link"],["zspr_parallelworldslink","byrna",0,[["Armor",3.0],["Regen",0.25],["MaxHp",5.0],["Luck",-0.25],["Might",-0.15]],["Shop",3000],"","series.link"],["zspr_penguinlink","ice_rod",0,[["Growth",0.1],["Might",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",10000],"","series.link"],["zspr_pinkribbonlink","hammer",0,[["Speed",0.4],["Duration",0.3],["Cooldown",0.15]],["Win","dark_palace"],"","series.link"],["zspr_rainbowlink","sword",0,[["Duration",0.3],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Bosses",56],"","series.link"],["zspr_robotlink","bow",0,[["Area",0.15],["Cooldown",-0.03],["Growth",-0.15],["MaxHp",-5.0]],["Win","death_mountain"],"","series.link"],["zspr_santahat_link","cane_of_somaria",0,[["Area",0.15],["DashCooldown",-0.2],["Might",-0.2]],["Win","hyrule_castle"],"","series.link"],["zspr_santalink","byrna",0,[["DashCooldown",-0.25],["Armor",4.0],["Growth",-0.15],["MaxHp",-5.0]],["Slain","rat"],"","series.link"],["shadow_link","sword",0,[["Might",0.15],["Cooldown",-0.04],["Luck",-0.2],["Growth",-0.2]],["Slain","ganon"],"","series.link"],["zspr_staticlink","hookshot",0,[["DashCooldown",-0.2],["Magnet",0.32],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Level",60],"","series.link"],["toon_link","hookshot",0,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Slain","blind"],"","series.link"],["zspr_totem_links","hookshot",0,[["MoveSpeed",0.2],["Cooldown",-0.04],["Area",-0.2]],["Win","hyrule_castle"],"","series.link"],["zspr_linktuniccolor","cane_of_somaria",0,[["Duration",0.25],["Regen",0.3],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Slain","ropa"],"","series.link"],["zspr_vanillalink","ice_rod",0,[["Growth",0.1],["Area",0.1],["Might",-0.2]],["Level",35],"","series.link"],["zspr_wolf_link","fire_rod",0,[["DashCooldown",-0.2],["Regen",0.2],["MaxHp",10.0],["Luck",-0.3],["Might",-0.15]],["Win","lost_woods"],"","series.link"],["zspr_wolf_link_tp","sword",0,[["MoveSpeed",0.15],["Might",0.1],["Armor",-2.0],["MaxHp",-10.0]],["Kills",13000],"","series.link"],["three_of_a_kind","boomerang",0,[["Luck",0.26],["MoveSpeed",0.2],["MaxHp",-15.0]],["Shop",2500],"The Legend of Zelda: Link's Awakening","series.hyrule"],["zspr_arrghus","byrna",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","arrghus"],"","series.hyrule"],["zspr_bsboy","hookshot",0,[["Might",0.1],["Area",0.1],["MoveSpeed",-0.1],["MaxHp",-10.0]],["Shop",1500],"","series.hyrule"],["zspr_bsgirl","fire_rod",0,[["Speed",0.4],["Growth",0.15],["DashCooldown",0.25],["MaxHp",-10.0]],["Win","swamp"],"","series.hyrule"],["zspr_bigkey","cane_of_somaria",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Slain","snapdragon"],"","series.hyrule"],["zspr_bob","cane_of_somaria",0,[["Speed",0.4],["Luck",0.3],["MaxHp",5.0],["Growth",-0.2],["Might",-0.05]],["Kills",64000],"","series.hyrule"],["zspr_bottle_o_goo","cane_of_somaria",0,[["Area",0.1],["Magnet",0.4],["DashCooldown",0.25],["MaxHp",-10.0]],["Win","ice_lake"],"","series.hyrule"],["zspr_botw_zelda","cane_of_somaria",0,[["Growth",0.15],["Magnet",0.32],["Might",-0.2]],["Kills",700],"","series.hyrule"],["zspr_casual_zelda","sword",0,[["Magnet",0.4],["Duration",0.25],["Cooldown",0.15]],["Shop",10000],"","series.hyrule"],["zspr_cucco","bees",0,[["Cooldown",-0.04],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","mc_hyrule_field"],"","series.hyrule"],["zspr_darkboy","cane_of_somaria",0,[["Area",0.1],["MoveSpeed",0.15],["DashCooldown",0.3],["MaxHp",-10.0]],["Bosses",113],"","series.hyrule"],["zspr_darkzelda","magic_powder",0,[["Might",0.15],["Duration",0.15],["Area",-0.2]],["Win","death_mountain"],"","series.hyrule"],["zspr_darkzora","fire_rod",0,[["Magnet",0.4],["Cooldown",-0.03],["MaxHp",5.0],["DashCooldown",0.25],["Might",-0.15]],["Shop",6500],"","series.hyrule"],["zspr_ezlo","magic_powder",0,[["Growth",0.15],["Duration",0.2],["MaxHp",-15.0]],["Win","mc_dark_castle"],"","series.hyrule"],["ganondorf","sword",0,[["Might",0.1],["Armor",1.0],["MaxHp",5.0],["MoveSpeed",-0.1],["DashCooldown",0.3],["Cooldown",0.04]],["AllOthers",null],"","series.hyrule"],["zelda_gothic","magic_powder",0,[["Area",0.1],["Duration",0.2],["Armor",-3.0],["Might",-0.1]],["Slain","ganon"],"","series.hyrule"],["zspr_hardhat_beetle","byrna",0,[["Armor",4.0],["MaxHp",5.0],["Might",-0.2]],["Slain","hardhat"],"","series.hyrule"],["zspr_hero_of_hyrule","sword",0,[["Growth",0.2],["Might",0.05],["DashCooldown",0.3],["MaxHp",-10.0]],["Bosses",134],"","series.hyrule"],["zspr_hint_tile","cane_of_somaria",0,[["Area",0.1],["Magnet",0.32],["Growth",-0.15],["MaxHp",-5.0]],["Shop",4000],"","series.hyrule"],["zspr_hoarder_bush","byrna",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Shop",2000],"","series.hyrule"],["zspr_hoarder_pot","byrna",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Kills",173000],"","series.hyrule"],["zspr_hoarder_rock","bombs",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Shop",3000],"","series.hyrule"],["zspr_hyruleknight","sword",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Win","mc_royal_valley"],"","series.hyrule"],["zspr_soldiersprite","sword",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",12500],"","series.hyrule"],["zspr_informant_woman","fire_rod",0,[["DashCooldown",-0.2],["Magnet",0.32],["MaxHp",5.0],["Cooldown",0.15]],["Level",21],"","series.hyrule"],["zspr_kholdstare","ice_rod",0,[["Armor",4.0],["Area",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","kholdstare"],"","series.hyrule"],["zspr_korok","gust_jar",0,[["Luck",0.26],["Magnet",0.4],["Might",0.05],["MaxHp",-15.0]],["Level",22],"","series.hyrule"],["zspr_linja","sword",0,[["Area",0.1],["Duration",0.2],["DashCooldown",0.2],["MaxHp",-10.0]],["Win","death_mountain"],"","series.hyrule"],["zspr_little_hylian","sword",0,[["Cooldown",-0.04],["Magnet",0.32],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Win","mc_minish_woods"],"","series.hyrule"],["zspr_lynel_botw","bow",0,[["Might",0.15],["MaxHp",5.0],["DashCooldown",0.3],["Cooldown",0.11]],["Slain","lynel"],"","series.hyrule"],["zspr_maiden","fire_rod",0,[["Area",0.15],["Cooldown",-0.03],["Might",-0.2]],["Kills",15000],"","series.hyrule"],["zspr_marin","ocarina",0,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Bosses",12],"","series.hyrule"],["zspr_medallions","cane_of_somaria",0,[["Duration",0.3],["Speed",0.4],["Might",-0.2]],["Shop",4000],"","series.hyrule"],["zspr_medli","flute",0,[["Duration",0.25],["MoveSpeed",0.15],["MaxHp",-15.0]],["Level",37],"","series.hyrule"],["zspr_ganon","boomerang",0,[["Might",0.15],["Armor",1.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",6500],"","series.hyrule"],["zspr_moblin","bow",0,[["MaxHp",10.0],["Might",0.05],["Luck",-0.2],["Cooldown",0.12]],["Slain","moblin"],"","series.hyrule"],["zspr_moosh","roc_feather",0,[["MaxHp",10.0],["Might",0.05],["MoveSpeed",-0.15],["Cooldown",0.06]],["Slain","soldier_green"],"","series.hyrule"],["zspr_navi","byrna",0,[["Growth",0.2],["DashCooldown",-0.2],["MaxHp",-15.0]],["Kills",1200],"","series.hyrule"],["nayru","ocarina",0,[["Regen",0.3],["Duration",0.25],["MaxHp",5.0],["Might",-0.2]],["Win","swamp"],"","series.hyrule"],["zspr_oldman","lantern",0,[["Growth",0.15],["Magnet",0.24],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Win","death_mountain"],"","series.hyrule"],["zspr_purplechest_bottle","cane_of_somaria",0,[["Duration",0.3],["MoveSpeed",0.1],["Luck",-0.3],["MaxHp",-10.0]],["Kills",6500],"","series.hyrule"],["ralph","sword",0,[["Might",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Kills",18000],"","series.hyrule"],["zspr_rat","bees",0,[["Growth",0.1],["Armor",3.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","rat"],"","series.hyrule"],["sheik","bow",0,[["MoveSpeed",0.2],["DashCooldown",-0.2],["Might",-0.2]],["Slain","vitreous"],"","series.hyrule"],["skull_kid","ocarina",0,[["Luck",0.3],["Duration",0.35],["MaxHp",-15.0]],["Slain","mothula"],"","series.hyrule"],["zspr_stalfos","boomerang",0,[["Regen",0.3],["Might",0.15],["Armor",-3.0],["MaxHp",-5.0]],["Slain","stalfos"],"","series.hyrule"],["subrosian","hammer",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Win","death_mountain"],"","series.hyrule"],["zspr_superbomb","bombs",0,[["Might",0.1],["Area",0.1],["MoveSpeed",-0.1],["MaxHp",-10.0]],["Win","desert"],"","series.hyrule"],["zspr_superbunny","bees",0,[["MoveSpeed",0.2],["Area",0.05],["Growth",-0.15],["MaxHp",-5.0]],["Level",48],"","series.hyrule"],["zspr_tetra","bombs",0,[["Luck",0.26],["Magnet",0.4],["Might",0.05],["MaxHp",-15.0]],["Level",36],"","series.hyrule"],["zspr_thief","boomerang",0,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Bosses",144],"","series.hyrule"],["zspr_tile","cane_of_somaria",0,[["Cooldown",-0.03],["DashCooldown",-0.25],["MaxHp",5.0],["MoveSpeed",-0.1],["Might",-0.1]],["Bosses",13],"","series.hyrule"],["zspr_tingle","magic_powder",0,[["Magnet",0.32],["Growth",0.15],["MaxHp",-15.0]],["Win","mc_castor_wilds"],"","series.hyrule"],["zspr_twilightprincesszelda","bow",0,[["Speed",0.35],["Luck",0.26],["MaxHp",5.0],["Might",-0.2]],["Slain","soldier_blue"],"","series.hyrule"],["zspr_vitreous","bees",0,[["Area",0.1],["Armor",2.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","vitreous"],"","series.hyrule"],["zspr_wizzrobe","fire_rod",0,[["DashCooldown",-0.2],["Area",0.15],["MaxHp",-15.0]],["Win","mc_wind_ruins"],"","series.hyrule"],["zelda","cane_of_somaria",0,[["Duration",0.25],["Growth",0.05],["Cooldown",-0.04],["Might",-0.2]],["Bosses",5],"","series.hyrule"],["sea_zora","fire_rod",0,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","arrghus"],"","series.hyrule"],["zspr_bandit","byrna",1,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Shop",15000],"Super Mario","series.Super Mario"],["zspr_birdo","slingshot",1,[["Speed",0.4],["Cooldown",-0.04],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Level",54],"Super Mario","series.Super Mario"],["zspr_boo","magic_powder",1,[["DashCooldown",-0.3],["Duration",0.3],["Might",-0.2]],["Slain","boo"],"Super Mario","series.Super Mario"],["zspr_boo_two","magic_powder",1,[["DashCooldown",-0.2],["Luck",0.26],["Might",0.1],["MaxHp",-15.0]],["Slain","boo"],"Super Mario","series.Super Mario"],["zspr_bowser","fire_rod",1,[["Might",0.1],["Armor",1.0],["MaxHp",5.0],["MoveSpeed",-0.1],["DashCooldown",0.3],["Cooldown",0.04]],["Shop",1500],"Super Mario","series.Super Mario"],["zspr_bowsette","fire_rod",1,[["Might",0.15],["Armor",1.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",52],"Super Mario","series.Super Mario"],["zspr_bowsette_red","din_fire",1,[["Might",0.15],["Area",0.05],["DashCooldown",0.25],["MaxHp",-10.0]],["Level",34],"Super Mario","series.Super Mario"],["zspr_bullet_bill","bombs",1,[["Might",0.1],["MoveSpeed",0.15],["DashCooldown",0.3],["MaxHp",-10.0]],["Kills",2800],"Super Mario","series.Super Mario"],["zspr_toadette_captain","bombs",1,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["DashCooldown",0.2],["Might",-0.15]],["Win","lost_woods"],"Super Mario","series.Super Mario"],["zspr_catboo","magic_powder",1,[["MoveSpeed",0.2],["Area",0.05],["Speed",-0.3],["MaxHp",-10.0]],["Level",58],"Super Mario","series.Super Mario"],["zspr_cheepcheep","ice_rod",1,[["MoveSpeed",0.2],["Speed",0.35],["MaxHp",-15.0]],["Shop",4000],"Super Mario","series.Super Mario"],["zspr_geno","bow",1,[["Speed",0.35],["Luck",0.23],["Might",0.1],["MaxHp",-15.0]],["Shop",6500],"Super Mario","series.Super Mario"],["zspr_goomba","slingshot",1,[["Growth",0.15],["MaxHp",5.0],["Might",-0.2]],["Bosses",3],"Super Mario","series.Super Mario"],["koopa_bros","boomerang",1,[["Armor",4.0],["MoveSpeed",0.1],["Might",-0.2]],["Slain","kammy"],"Super Mario","series.Super Mario"],["zspr_lakitu","bombs",1,[["MoveSpeed",0.2],["Area",0.05],["MaxHp",-15.0]],["Bosses",24],"Super Mario","series.Super Mario"],["zspr_luigi","gust_jar",1,[["DashCooldown",-0.2],["Magnet",0.32],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Win","swamp"],"Super Mario","series.Super Mario"],["zspr_mallow_cat","hammer",1,[["Speed",0.35],["Armor",4.0],["Growth",-0.15],["MaxHp",-5.0]],["Shop",15000],"Super Mario","series.Super Mario"],["mario","roc_feather",1,[["DashCooldown",-0.25],["Luck",0.3],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Bosses",15],"Super Mario","series.Super Mario"],["zspr_mariocappy","boomerang",1,[["MoveSpeed",0.2],["DashCooldown",-0.25],["Armor",-2.0],["MaxHp",-10.0]],["Slain","kholdstare"],"Super Mario","series.Super Mario"],["shy_guy","ice_rod",1,[["Luck",0.3],["MaxHp",10.0],["Growth",-0.2],["Might",-0.05]],["Kills",15000],"Super Mario","series.Super Mario"],["paper_mario","hammer",1,[["Armor",4.0],["DashCooldown",-0.3],["MaxHp",-15.0]],["Shop",4000],"Super Mario","series.Super Mario"],["zspr_piranha_plant","fire_rod",1,[["MaxHp",10.0],["Armor",2.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","zora"],"Super Mario","series.Super Mario"],["zspr_mushy","byrna",1,[["Duration",0.3],["DashCooldown",-0.25],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",1000],"Super Mario","series.Super Mario"],["zspr_peach","bombs",1,[["Luck",0.3],["DashCooldown",-0.25],["MaxHp",5.0],["Might",-0.2]],["Shop",10000],"Super Mario","series.Super Mario"],["zspr_roykoopa","hammer",1,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Bosses",2],"Super Mario","series.Super Mario"],["zspr_shy_gal","hookshot",1,[["DashCooldown",-0.2],["Might",0.15],["Speed",-0.3],["MaxHp",-10.0]],["Shop",5000],"Super Mario","series.Super Mario"],["zspr_mario_tanooki","roc_feather",1,[["Armor",4.0],["DashCooldown",-0.25],["Might",-0.2]],["Win","ice_lake"],"Super Mario","series.Super Mario"],["zspr_toad","bombs",1,[["MoveSpeed",0.2],["Cooldown",-0.04],["Might",-0.2]],["Slain","moblin"],"Super Mario","series.Super Mario"],["zspr_toadette","bombs",1,[["MoveSpeed",0.2],["Luck",0.26],["MaxHp",-15.0]],["Win","desert"],"Super Mario","series.Super Mario"],["zspr_vivian","fire_rod",1,[["DashCooldown",-0.2],["Area",0.15],["MaxHp",-15.0]],["Shop",5000],"Super Mario","series.Super Mario"],["zspr_wario","hammer",1,[["Might",0.1],["Magnet",0.32],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Bosses",118],"Super Mario","series.Super Mario"],["zspr_yoshi","hookshot",1,[["Magnet",0.32],["DashCooldown",-0.2],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Win","dark_palace"],"Super Mario","series.Super Mario"],["zspr_bronzor","byrna",1,[["Armor",3.0],["Duration",0.2],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",10000],"Pokémon","series.Pokémon"],["celebi","ocarina",1,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Win","lost_woods"],"Pokémon","series.Pokémon"],["zspr_charizard","fire_rod",1,[["Might",0.1],["Area",0.1],["Armor",-2.0],["MaxHp",-10.0]],["Kills",27000],"Pokémon","series.Pokémon"],["zspr_decidueye","bow",1,[["Speed",0.4],["DashCooldown",-0.3],["Might",0.05],["MaxHp",-15.0]],["Bosses",103],"Pokémon","series.Pokémon"],["zspr_dragonite","ocarina",1,[["Might",0.15],["MaxHp",5.0],["DashCooldown",0.3],["Cooldown",0.11]],["Shop",6500],"Pokémon","series.Pokémon"],["gengar","magic_powder",1,[["Might",0.15],["DashCooldown",-0.25],["MaxHp",-15.0]],["Slain","gibdo"],"Pokémon","series.Pokémon"],["zspr_kecleon","hookshot",1,[["Luck",0.3],["DashCooldown",-0.25],["MaxHp",5.0],["Might",-0.2]],["Shop",1500],"Pokémon","series.Pokémon"],["zspr_lapras","ice_rod",1,[["MaxHp",10.0],["Armor",2.0],["MoveSpeed",-0.15],["Might",-0.1]],["Level",12],"Pokémon","series.Pokémon"],["zspr_lucario","lantern",1,[["Might",0.15],["DashCooldown",-0.25],["Armor",-2.0],["MaxHp",-10.0]],["Bosses",6],"Pokémon","series.Pokémon"],["magikarp","roc_feather",1,[["Luck",0.26],["Magnet",0.32],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",1000000],"Pokémon","series.Pokémon"],["zspr_missingno","sword",1,[["Luck",0.26],["Magnet",0.4],["Might",0.05],["MaxHp",-15.0]],["Shop",20000],"Pokémon","series.Pokémon"],["zspr_pikachu","magic_powder",1,[["MoveSpeed",0.2],["Cooldown",-0.04],["MaxHp",-15.0]],["Level",23],"Pokémon","series.Pokémon"],["zspr_psyduck","ice_rod",1,[["Area",0.1],["Duration",0.2],["Growth",-0.15],["MaxHp",-5.0]],["Kills",4900],"Pokémon","series.Pokémon"],["zspr_shuppet","magic_powder",1,[["DashCooldown",-0.25],["Duration",0.35],["MaxHp",-15.0]],["Bosses",3],"Pokémon","series.Pokémon"],["zspr_slowpoke","ice_rod",1,[["MaxHp",10.0],["Regen",0.3],["MoveSpeed",-0.1],["Might",-0.1]],["Shop",3000],"Pokémon","series.Pokémon"],["zspr_squirtle","ice_rod",1,[["Armor",3.0],["Cooldown",-0.03],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",2000],"Pokémon","series.Pokémon"],["zspr_vaporeon","ice_rod",1,[["Armor",4.0],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Win","hyrule_field"],"Pokémon","series.Pokémon"],["aw_black","bombs",1,[["Area",0.1],["Might",0.1],["DashCooldown",0.25],["MaxHp",-10.0]],["Bosses",50],"Advance Wars","series.Advance Wars"],["aw_blue","ice_rod",1,[["Armor",3.0],["Growth",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Bosses",20],"Advance Wars","series.Advance Wars"],["aw_green","boomerang",1,[["MoveSpeed",0.15],["Speed",0.35],["Armor",-3.0],["MaxHp",-5.0]],["Bosses",40],"Advance Wars","series.Advance Wars"],["aw_orange","bow",1,[["Might",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Bosses",10],"Advance Wars","series.Advance Wars"],["aw_yellow","fire_rod",1,[["Might",0.05],["MaxHp",10.0],["Cooldown",0.14]],["Bosses",30],"Advance Wars","series.Advance Wars"],["zspr_gooey","hookshot",1,[["Regen",0.2],["MaxHp",10.0],["Might",-0.15]],["Kills",200000],"Kirby","series.Kirby"],["zspr_kirby_meta","gust_jar",1,[["Growth",0.15],["MaxHp",5.0],["Might",-0.2]],["Level",16],"Kirby","series.Kirby"],["zspr_kirby_d3","gust_jar",1,[["Duration",0.3],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",12500],"Kirby","series.Kirby"],["kirby_falcon","din_fire",1,[["Might",0.2],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","flail_knight"],"Kirby","series.Kirby"],["kirby_gw","magic_powder",1,[["Luck",0.26],["Duration",0.35],["Might",-0.2]],["Bosses",10],"Kirby","series.Kirby"],["zspr_metroid","magic_powder",1,[["Regen",0.3],["MaxHp",10.0],["MoveSpeed",-0.1],["Might",-0.1]],["Level",17],"Metroid","series.Metroid"],["zspr_samus","bow",1,[["Speed",0.35],["Might",0.15],["DashCooldown",0.3],["MaxHp",-10.0]],["Level",27],"Metroid","series.Metroid"],["zspr_samus_classic","bombs",1,[["Armor",4.0],["Area",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",2000],"Metroid","series.Metroid"],["zspr_samus_sm","bow",1,[["Armor",3.0],["Speed",0.4],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",2000],"Metroid","series.Metroid"],["zspr_zerosuitsamus","hookshot",1,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Shop",1000],"Metroid","series.Metroid"],["zspr_ness","fire_rod",1,[["Luck",0.26],["Area",0.15],["MaxHp",-15.0]],["Bosses",91],"EarthBound","series.EarthBound"],["zspr_paula","fire_rod",1,[["Area",0.15],["Cooldown",-0.04],["MaxHp",-15.0]],["Kills",113000],"EarthBound","series.EarthBound"],["zspr_pokey","cane_of_somaria",1,[["MoveSpeed",0.2],["Area",0.05],["Might",-0.2]],["Shop",8000],"EarthBound","series.EarthBound"],["zspr_beau","sword",1,[["Armor",4.0],["MoveSpeed",0.1],["Cooldown",0.15]],["Bosses",2],"Animal Crossing","series.Animal Crossing"],["zspr_rover","magic_powder",1,[["Area",0.1],["Luck",0.3],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Slain","eyegore"],"Animal Crossing","series.Animal Crossing"],["blue_falcon","fire_rod",1,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Level",35],"F-Zero","series.misc"],["game_watch","hammer",1,[["Luck",0.26],["Might",0.15],["MaxHp",-15.0]],["Shop",50000],"Game & Watch","series.misc"],["zspr_inkling","bow",1,[["Cooldown",-0.04],["MoveSpeed",0.2],["Armor",-2.0],["MaxHp",-10.0]],["Shop",4000],"Splatoon","series.misc"],["arwing","bow",1,[["Speed",0.4],["Cooldown",-0.04],["MoveSpeed",0.1],["MaxHp",-15.0]],["Kills",25000],"Star Fox","series.misc"],["zspr_mike_jones","fire_rod",1,[["Regen",0.3],["Speed",0.4],["MaxHp",5.0],["MoveSpeed",-0.1],["Might",-0.1]],["Level",44],"StarTropics","series.misc"],["zspr_nia","byrna",1,[["MoveSpeed",0.1],["Area",0.1],["Luck",-0.25],["MaxHp",-10.0]],["Win","dark_palace"],"Xenoblade Chronicles","series.misc"],["zspr_slime","roc_feather",2,[["Luck",0.3],["Growth",0.15],["Might",-0.2]],["Shop",12500],"Dragon Quest","series.Dragon Quest"],["dq_dwarf","hammer",2,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Slain","hinox"],"Dragon Quest","series.Dragon Quest"],["dq_elf","bow",2,[["Speed",0.35],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","lost_woods"],"Dragon Quest","series.Dragon Quest"],["dq_elf_queen","magic_powder",2,[["Duration",0.3],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Level",28],"Dragon Quest","series.Dragon Quest"],["dq_fighter_f","roc_feather",2,[["MoveSpeed",0.2],["DashCooldown",-0.25],["Armor",-2.0],["MaxHp",-10.0]],["Kills",6000],"Dragon Quest","series.Dragon Quest"],["dq_fighter_m","roc_feather",2,[["Might",0.1],["MoveSpeed",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Kills",6000],"Dragon Quest","series.Dragon Quest"],["dq_hero_m","sword",2,[["Might",0.1],["Armor",3.0],["Growth",-0.15],["MaxHp",-5.0]],["Win","pyramid"],"Dragon Quest","series.Dragon Quest"],["dq_hero_f","sword",2,[["Might",0.2],["Regen",0.2],["DashCooldown",0.3],["MaxHp",-10.0]],["Win","pyramid"],"Dragon Quest","series.Dragon Quest"],["dq_jester_f","boomerang",2,[["Luck",0.3],["DashCooldown",-0.25],["MaxHp",5.0],["Armor",-3.0],["Might",-0.1]],["Shop",1500],"Dragon Quest","series.Dragon Quest"],["dq_jester_m","ocarina",2,[["Luck",0.26],["Duration",0.35],["Might",-0.2]],["Shop",1500],"Dragon Quest","series.Dragon Quest"],["dq_mage_f","ice_rod",2,[["Area",0.1],["Might",0.1],["MaxHp",-15.0]],["Kills",12000],"Dragon Quest","series.Dragon Quest"],["dq_mage_m","fire_rod",2,[["Area",0.15],["Cooldown",-0.03],["Armor",-2.0],["MaxHp",-10.0]],["Kills",12000],"Dragon Quest","series.Dragon Quest"],["dq_merchant_f","hookshot",2,[["Luck",0.3],["Growth",0.15],["Might",-0.2]],["Shop",2500],"Dragon Quest","series.Dragon Quest"],["dq_merchant_m","slingshot",2,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Cooldown",0.15]],["Shop",2500],"Dragon Quest","series.Dragon Quest"],["dq_nun","ocarina",2,[["Regen",0.3],["Growth",0.2],["Might",-0.2]],["Shop",2000],"Dragon Quest","series.Dragon Quest"],["dq_pilgrim_f","byrna",2,[["Regen",0.3],["Duration",0.25],["MaxHp",5.0],["Might",-0.2]],["Level",20],"Dragon Quest","series.Dragon Quest"],["dq_pilgrim_m","byrna",2,[["Regen",0.3],["Armor",3.0],["MaxHp",5.0],["Might",-0.2]],["Level",20],"Dragon Quest","series.Dragon Quest"],["dq_pirate_m","bombs",2,[["MaxHp",10.0],["Might",0.05],["Luck",-0.2],["Cooldown",0.12]],["Bosses",8],"Dragon Quest","series.Dragon Quest"],["dq_pirate_f","hookshot",2,[["Might",0.1],["Speed",0.35],["Armor",-3.0],["MaxHp",-5.0]],["Bosses",35],"Dragon Quest","series.Dragon Quest"],["dq_priest","lantern",2,[["Regen",0.2],["MaxHp",10.0],["Might",-0.15]],["Kills",10000],"Dragon Quest","series.Dragon Quest"],["dq_sage_f","cane_of_somaria",2,[["Area",0.1],["Duration",0.25],["MaxHp",-15.0]],["Level",40],"Dragon Quest","series.Dragon Quest"],["dq_sage_m","cane_of_somaria",2,[["Area",0.15],["Regen",0.25],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",40],"Dragon Quest","series.Dragon Quest"],["dq_thief_f","slingshot",2,[["MoveSpeed",0.15],["Magnet",0.4],["Armor",-2.0],["MaxHp",-10.0]],["Win","thieves_town"],"Dragon Quest","series.Dragon Quest"],["dq_thief_m","boomerang",2,[["MoveSpeed",0.2],["Luck",0.26],["MaxHp",-15.0]],["Win","thieves_town"],"Dragon Quest","series.Dragon Quest"],["dq_warrior_f","sword",2,[["Might",0.1],["Armor",3.0],["Cooldown",0.15]],["Bosses",12],"Dragon Quest","series.Dragon Quest"],["dq_warrior_m","sword",2,[["MaxHp",10.0],["Armor",2.0],["MoveSpeed",-0.15],["Might",-0.1]],["Bosses",12],"Dragon Quest","series.Dragon Quest"],["zspr_blackmage","fire_rod",2,[["Area",0.1],["Might",0.1],["MaxHp",-15.0]],["Kills",8700],"Final Fantasy","series.Final Fantasy"],["zspr_boco","roc_feather",2,[["MoveSpeed",0.2],["DashCooldown",-0.2],["Might",-0.2]],["Level",14],"Final Fantasy","series.Final Fantasy"],["zspr_cactuar","slingshot",2,[["DashCooldown",-0.25],["MoveSpeed",0.2],["MaxHp",-15.0]],["Bosses",108],"Final Fantasy","series.Final Fantasy"],["zspr_celes","ice_rod",2,[["Might",0.1],["Armor",3.0],["Luck",-0.3],["MaxHp",-10.0]],["Slain","trinexx"],"Final Fantasy","series.Final Fantasy"],["zspr_locke_merchant","sword",2,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Slain","ganon"],"Final Fantasy","series.Final Fantasy"],["zspr_freya","roc_feather",2,[["Might",0.1],["MoveSpeed",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Win","hyrule_castle"],"Final Fantasy","series.Final Fantasy"],["zspr_fujin","boomerang",2,[["Area",0.15],["Cooldown",-0.04],["MaxHp",-15.0]],["Kills",150000],"Final Fantasy","series.Final Fantasy"],["zspr_kain","roc_feather",2,[["Might",0.15],["DashCooldown",-0.25],["Area",-0.2]],["Kills",900],"Final Fantasy","series.Final Fantasy"],["zspr_kefka","fire_rod",2,[["Might",0.1],["Area",0.1],["MaxHp",-15.0]],["Shop",10000],"Final Fantasy","series.Final Fantasy"],["zspr_lest","cane_of_somaria",2,[["Duration",0.3],["Magnet",0.32],["Might",-0.2]],["Bosses",8],"Final Fantasy","series.Final Fantasy"],["zspr_locke","sword",2,[["Luck",0.26],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","thieves_town"],"Final Fantasy","series.Final Fantasy"],["zspr_mog","ocarina",2,[["Luck",0.26],["Regen",0.2],["Might",0.15],["MaxHp",-15.0]],["Win","pyramid"],"Final Fantasy","series.Final Fantasy"],["zspr_red_mage","fire_rod",2,[["Area",0.1],["Might",0.1],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",6500],"Final Fantasy","series.Final Fantasy"],["zspr_rydia","bees",2,[["Duration",0.3],["Growth",0.1],["MaxHp",-15.0]],["Bosses",3],"Final Fantasy","series.Final Fantasy"],["zspr_shadow","bow",2,[["MoveSpeed",0.2],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Win","desert"],"Final Fantasy","series.Final Fantasy"],["zspr_squall","sword",2,[["Might",0.15],["Luck",0.26],["Growth",-0.15],["MaxHp",-5.0]],["Level",47],"Final Fantasy","series.Final Fantasy"],["zspr_terra","fire_rod",2,[["Might",0.1],["Area",0.1],["MaxHp",-15.0]],["Bosses",11],"Final Fantasy","series.Final Fantasy"],["zspr_ultros","hookshot",2,[["Area",0.1],["MaxHp",5.0],["Growth",-0.1],["Might",-0.1]],["Shop",10000],"Final Fantasy","series.Final Fantasy"],["vivi","fire_rod",2,[["Area",0.15],["Cooldown",-0.04],["MaxHp",-15.0]],["Slain","kholdstare"],"Final Fantasy","series.Final Fantasy"],["zspr_whitemage","byrna",2,[["Regen",0.3],["Duration",0.25],["MaxHp",5.0],["Might",-0.2]],["Shop",1500],"Final Fantasy","series.Final Fantasy"],["ayla","boomerang",2,[["Might",0.1],["MoveSpeed",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Win","desert"],"Chrono Trigger","series.Chrono Trigger"],["crono","sword",2,[["Might",0.1],["Speed",0.35],["Armor",-3.0],["MaxHp",-5.0]],["Win","hyrule_castle"],"Chrono Trigger","series.Chrono Trigger"],["frog","sword",2,[["Armor",4.0],["DashCooldown",-0.3],["Area",-0.2]],["Win","swamp"],"Chrono Trigger","series.Chrono Trigger"],["lucca","fire_rod",2,[["Area",0.15],["Growth",0.05],["MaxHp",-15.0]],["Kills",22000],"Chrono Trigger","series.Chrono Trigger"],["magus","cane_of_somaria",2,[["Area",0.1],["Duration",0.2],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Win","dark_palace"],"Chrono Trigger","series.Chrono Trigger"],["zspr_magus","magic_powder",2,[["Area",0.1],["Might",0.1],["MaxHp",-15.0]],["Shop",5000],"Chrono Trigger","series.Chrono Trigger"],["marle","bow",2,[["Regen",0.25],["Speed",0.4],["MaxHp",5.0],["Armor",-2.0],["Might",-0.1]],["Win","ice_lake"],"Chrono Trigger","series.Chrono Trigger"],["robo","hookshot",2,[["MaxHp",10.0],["Might",0.05],["MoveSpeed",-0.15],["Cooldown",0.06]],["Bosses",26],"Chrono Trigger","series.Chrono Trigger"],["co_esquie","magic_powder",2,[["MaxHp",5.0],["Area",0.1],["MoveSpeed",-0.1],["Might",-0.1]],["Shop",5000],"Clair Obscur: Expedition 33","series.Clair Obscur: Expedition 33"],["co_gustave","sword",2,[["Might",0.15],["Cooldown",-0.03],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",1500],"Clair Obscur: Expedition 33","series.Clair Obscur: Expedition 33"],["co_lune","fire_rod",2,[["Area",0.15],["Cooldown",-0.04],["MaxHp",-15.0]],["Shop",3000],"Clair Obscur: Expedition 33","series.Clair Obscur: Expedition 33"],["co_maelle","sword",2,[["MoveSpeed",0.2],["Luck",0.26],["MaxHp",-15.0]],["Shop",2000],"Clair Obscur: Expedition 33","series.Clair Obscur: Expedition 33"],["co_monoco","hammer",2,[["Might",0.15],["Armor",1.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",4000],"Clair Obscur: Expedition 33","series.Clair Obscur: Expedition 33"],["co_sciel","boomerang",2,[["Luck",0.26],["Duration",0.35],["Might",-0.2]],["Shop",3000],"Clair Obscur: Expedition 33","series.Clair Obscur: Expedition 33"],["co_verso","sword",2,[["Might",0.15],["Luck",0.26],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",6500],"Clair Obscur: Expedition 33","series.Clair Obscur: Expedition 33"],["zspr_sora","sword",2,[["MoveSpeed",0.2],["Might",0.05],["Luck",-0.3],["MaxHp",-10.0]],["Shop",20000],"Kingdom Hearts","series.Kingdom Hearts"],["zspr_sora_kh1","sword",2,[["Area",0.1],["Magnet",0.32],["Growth",-0.15],["MaxHp",-5.0]],["Level",41],"Kingdom Hearts","series.Kingdom Hearts"],["zspr_dekar","sword",2,[["Might",0.15],["MaxHp",5.0],["Growth",-0.15],["Cooldown",0.07]],["Slain","gibdo"],"Lufia","series.Lufia"],["zspr_selan","bow",2,[["MoveSpeed",0.2],["Cooldown",-0.04],["Speed",-0.3],["MaxHp",-10.0]],["Slain","mothula"],"Lufia","series.Lufia"],["zspr_popoi","boomerang",2,[["Luck",0.26],["Cooldown",-0.04],["MaxHp",5.0],["Growth",-0.1],["Might",-0.1]],["Slain","popo"],"Secret of Mana","series.Secret of Mana"],["zspr_primm","bombs",2,[["MoveSpeed",0.2],["Luck",0.26],["Speed",-0.3],["MaxHp",-10.0]],["Shop",5000],"Secret of Mana","series.Secret of Mana"],["zspr_ark","sword",2,[["MoveSpeed",0.2],["DashCooldown",-0.25],["Armor",-2.0],["MaxHp",-10.0]],["Shop",8000],"Terranigma","series.Terranigma"],["zspr_ark_dorana","sword",2,[["Might",0.15],["DashCooldown",-0.25],["MaxHp",-15.0]],["Level",19],"Terranigma","series.Terranigma"],["zspr_frisk","byrna",2,[["Regen",0.2],["DashCooldown",-0.2],["MaxHp",10.0],["Might",-0.2]],["Shop",5000],"Undertale and Deltarune","series.Undertale and Deltarune"],["zspr_susie","hammer",2,[["Might",0.15],["MaxHp",5.0],["Luck",-0.25],["Cooldown",0.13]],["Shop",1000],"Undertale and Deltarune","series.Undertale and Deltarune"],["zspr_adol","sword",2,[["Might",0.1],["MoveSpeed",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Slain","buzz_blob"],"Ys","series.Ys"],["zspr_yunica","hammer",2,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Kills",24000],"Ys","series.Ys"],["zspr_remeer","cane_of_somaria",2,[["Armor",4.0],["Regen",0.2],["MaxHp",5.0],["Area",-0.2]],["Shop",1500],"Brain Lord","series.misc"],["zspr_terry","hammer",2,[["Might",0.15],["MaxHp",5.0],["DashCooldown",0.3],["Cooldown",0.11]],["Kills",10000],"Contact","series.misc"],["zspr_will","flute",2,[["DashCooldown",-0.3],["Growth",0.15],["Might",-0.2]],["Level",20],"Illusion of Gaia","series.misc"],["zspr_navirou","magic_powder",2,[["Armor",4.0],["Regen",0.2],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","vulture"],"Monster Hunter Stories","series.misc"],["zspr_cornelius","sword",2,[["Cooldown",-0.04],["Speed",0.3],["MaxHp",5.0],["Growth",-0.1],["Might",-0.1]],["Shop",15000],"Odin Sphere","series.misc"],["zspr_stan","sword",2,[["MoveSpeed",0.15],["Armor",2.0],["Speed",-0.2],["MaxHp",-10.0]],["Bosses",9],"Okage: Shadow King","series.misc"],["zspr_brian","cane_of_somaria",2,[["Magnet",0.32],["MoveSpeed",0.15],["Speed",-0.25],["MaxHp",-10.0]],["Level",57],"Quest 64","series.misc"],["zspr_jack_frost","ice_rod",2,[["Cooldown",-0.03],["Might",0.15],["Growth",-0.15],["MaxHp",-5.0]],["Shop",1000],"Shin Megami Tensei","series.misc"],["zspr_blazer","sword",2,[["Might",0.1],["Growth",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Win","dark_palace"],"Soul Blazer","series.misc"],["zspr_kinu","cane_of_somaria",2,[["Cooldown",-0.04],["Luck",0.3],["MaxHp",5.0],["Might",-0.2]],["Kills",36000],"Temtem","series.misc"],["zspr_gretis","bees",2,[["Area",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Shop",8000],"","series.misc"],["zspr_niddraig","hammer",2,[["Magnet",0.32],["DashCooldown",-0.25],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Level",13],"","series.misc"],["zspr_cirno","ice_rod",3,[["Might",0.15],["Area",0.05],["Growth",-0.15],["MaxHp",-5.0]],["Slain","kodongo"],"Touhou Project","series.Touhou Project"],["zspr_marisa","fire_rod",3,[["Might",0.15],["Luck",0.26],["Armor",-2.0],["MaxHp",-10.0]],["Shop",2000],"Touhou Project","series.Touhou Project"],["zspr_momiji","sword",3,[["Armor",4.0],["DashCooldown",-0.25],["Growth",-0.15],["MaxHp",-5.0]],["Bosses",17],"Touhou Project","series.Touhou Project"],["zspr_rumia","magic_powder",3,[["Duration",0.2],["Area",0.1],["Luck",-0.3],["MaxHp",-10.0]],["Shop",1500],"Touhou Project","series.Touhou Project"],["zspr_ema_skye","magic_powder",3,[["Luck",0.3],["Growth",0.15],["Might",-0.2]],["Slain","helmasaur_king"],"Ace Attorney","series.Ace Attorney"],["zspr_phoenix_wright","magic_powder",3,[["Magnet",0.4],["Might",0.1],["Growth",-0.15],["MaxHp",-5.0]],["Kills",7500],"Ace Attorney","series.Ace Attorney"],["zspr_badeline","fire_rod",3,[["Might",0.15],["DashCooldown",-0.2],["Luck",-0.3],["MaxHp",-10.0]],["Kills",800],"Celeste","series.Celeste"],["zspr_madeline","sword",3,[["DashCooldown",-0.25],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","hyrule_field"],"Celeste","series.Celeste"],["zspr_hollow_knight","sword",3,[["DashCooldown",-0.25],["Might",0.15],["MaxHp",-15.0]],["Shop",2000],"Hollow Knight","series.Hollow Knight"],["zspr_hollow_knight_winter","sword",3,[["DashCooldown",-0.3],["Cooldown",-0.03],["Might",0.1],["MaxHp",-15.0]],["Win","ice_lake"],"Hollow Knight","series.Hollow Knight"],["zspr_corona","magic_powder",3,[["Speed",0.4],["Cooldown",-0.04],["MaxHp",5.0],["Area",-0.2]],["Win","lost_woods"],"King's Quest","series.King's Quest"],["zspr_king_graham","slingshot",3,[["Luck",0.3],["Growth",0.15],["Might",-0.2]],["Level",29],"King's Quest","series.King's Quest"],["ashe","bow",3,[["Cooldown",-0.03],["Speed",0.35],["Might",0.1],["MaxHp",-10.0],["Armor",-2.0]],["Shop",3000],"League of Legends","series.League of Legends"],["shaco","cane_of_somaria",3,[["Luck",0.26],["DashCooldown",-0.2],["Might",0.1],["MaxHp",-15.0]],["Shop",3500],"League of Legends","series.League of Legends"],["zspr_rottytops","bees",3,[["Regen",0.3],["MaxHp",10.0],["MoveSpeed",-0.1],["Might",-0.1]],["Bosses",44],"Shantae","series.Shantae"],["zspr_shantae","hookshot",3,[["MoveSpeed",0.2],["Duration",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Kills",500],"Shantae","series.Shantae"],["zspr_hat_kid","sword",3,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Shop",20000],"A Hat in Time","series.misc"],["crewmate","bombs",3,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Might",-0.2]],["Kills",8000],"Among Us","series.misc"],["zspr_jason_frudnick","bow",3,[["Speed",0.4],["Magnet",0.24],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",20000],"Blaster Master","series.misc"],["zspr_lily","ice_rod",3,[["Area",0.1],["MoveSpeed",0.1],["Speed",-0.2],["MaxHp",-10.0]],["Shop",2000],"Blossom Tales","series.misc"],["simon","hookshot",3,[["Might",0.15],["MaxHp",5.0],["MoveSpeed",-0.15],["Cooldown",0.08]],["Slain","agahnim"],"Castlevania","series.misc"],["zspr_conker","slingshot",3,[["Luck",0.26],["Might",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Level",40],"Conker","series.misc"],["zspr_cadence","sword",3,[["Cooldown",-0.04],["Might",0.15],["DashCooldown",0.25],["MaxHp",-10.0]],["Slain","bari"],"Crypt of the NecroDancer","series.misc"],["zspr_solaire","sword",3,[["Armor",4.0],["Might",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Kills",85000],"Dark Souls","series.misc"],["zspr_pete","ice_rod",3,[["DashCooldown",-0.25],["MoveSpeed",0.2],["Area",-0.2]],["Slain","lanmola"],"Harvest Moon","series.misc"],["crusader","sword",3,[["Might",0.1],["Armor",3.0],["DashCooldown",0.25],["MaxHp",-10.0]],["Slain","force_gem_knight"],"History","series.misc"],["zspr_trogdor","din_fire",3,[["Might",0.15],["Area",0.05],["DashCooldown",0.25],["MaxHp",-10.0]],["Kills",5700],"Homestar Runner","series.misc"],["zspr_megaman_x","bow",3,[["Speed",0.4],["Growth",0.15],["MaxHp",-15.0]],["Shop",12500],"Mega Man X","series.misc"],["noob_saibot","hookshot",3,[["DashCooldown",-0.25],["Might",0.15],["MaxHp",-15.0]],["Shop",3000],"Mortal Kombat","series.misc"],["zspr_niko","lantern",3,[["Luck",0.26],["Growth",0.2],["MaxHp",-15.0]],["Shop",10000],"OneShot","series.misc"],["zspr_ori","byrna",3,[["DashCooldown",-0.25],["MoveSpeed",0.2],["MaxHp",-15.0]],["Shop",1500],"Ori","series.misc"],["zspr_clyde","byrna",3,[["Luck",0.26],["MoveSpeed",0.2],["Might",-0.2]],["Win","dark_palace"],"Pac-Man","series.misc"],["zspr_plagueknight","bombs",3,[["Area",0.1],["Might",0.1],["MaxHp",-15.0]],["Shop",5000],"Shovel Knight","series.misc"],["sonic","roc_feather",3,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Win","desert"],"Sonic the Hedgehog","series.misc"],["zspr_ryu","fire_rod",3,[["Might",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Kills",55000],"Street Fighter","series.misc"],["zspr_supermeatboy","roc_feather",3,[["MoveSpeed",0.2],["DashCooldown",-0.25],["MaxHp",-15.0]],["Shop",8000],"Super Meat Boy","series.misc"],["zspr_pyro","fire_rod",3,[["Area",0.1],["Duration",0.25],["Armor",-2.0],["MaxHp",-10.0]],["Bosses",124],"Team Fortress 2","series.misc"],["isaac","slingshot",3,[["Cooldown",-0.03],["Speed",0.35],["Might",0.1],["MaxHp",-15.0]],["Shop",3000],"The Binding of Isaac","series.misc"],["zspr_ty","boomerang",3,[["Cooldown",-0.04],["MoveSpeed",0.2],["Armor",-2.0],["MaxHp",-10.0]],["Shop",20000],"Ty the Tasmanian Tiger","series.misc"],["zspr_valeera","sword",3,[["Luck",0.26],["DashCooldown",-0.2],["Might",0.1],["MaxHp",-15.0]],["Shop",15000],"Warcraft","series.misc"],["zspr_abigail","magic_powder",3,[["Duration",0.3],["Area",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",6500],"","series.misc"],["zspr_alice","ice_rod",3,[["Growth",0.15],["DashCooldown",-0.25],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Win","death_mountain"],"","series.misc"],["zspr_hidari","bees",3,[["Magnet",0.32],["Speed",0.3],["MaxHp",5.0],["Area",-0.2]],["Shop",6500],"","series.misc"],["gaara","gust_jar",4,[["Armor",4.0],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",3500],"Naruto","series.Naruto"],["jiraiya","ocarina",4,[["Magnet",0.32],["Area",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",4500],"Naruto","series.Naruto"],["kakashi","hookshot",4,[["Cooldown",-0.04],["Duration",0.35],["Might",-0.2]],["Shop",4000],"Naruto","series.Naruto"],["konohamaru","bombs",4,[["Luck",0.26],["Growth",0.2],["MaxHp",-15.0]],["Shop",2000],"Naruto","series.Naruto"],["might_guy","din_fire",4,[["Might",0.15],["MoveSpeed",0.05],["Luck",-0.3],["MaxHp",-10.0]],["Shop",4000],"Naruto","series.Naruto"],["naruto","bees",4,[["Cooldown",-0.03],["Regen",0.2],["MaxHp",10.0],["Might",-0.2]],["Shop",2500],"Naruto","series.Naruto"],["rock_lee","roc_feather",4,[["MoveSpeed",0.2],["DashCooldown",-0.25],["Area",-0.2]],["Shop",3000],"Naruto","series.Naruto"],["sakura","hammer",4,[["Might",0.2],["Regen",0.2],["DashCooldown",0.3],["MaxHp",-10.0]],["Shop",2500],"Naruto","series.Naruto"],["sasuke","fire_rod",4,[["Might",0.15],["Cooldown",-0.03],["Luck",-0.3],["MaxHp",-10.0]],["Shop",3000],"Naruto","series.Naruto"],["zabuza","sword",4,[["Might",0.05],["MaxHp",10.0],["Cooldown",0.14]],["Shop",3500],"Naruto","series.Naruto"],["zspr_blossom","ice_rod",4,[["Cooldown",-0.04],["MoveSpeed",0.2],["MaxHp",-15.0]],["Bosses",81],"The Powerpuff Girls","series.The Powerpuff Girls"],["zspr_bubbles","ocarina",4,[["Luck",0.26],["Cooldown",-0.04],["Might",0.1],["MaxHp",-15.0]],["Shop",6500],"The Powerpuff Girls","series.The Powerpuff Girls"],["zspr_buttercup","hammer",4,[["Might",0.15],["DashCooldown",-0.2],["Growth",-0.15],["MaxHp",-5.0]],["Bosses",4],"The Powerpuff Girls","series.The Powerpuff Girls"],["zspr_powerpuff_girl","bombs",4,[["Speed",0.4],["Luck",0.3],["MaxHp",5.0],["Growth",-0.2],["Might",-0.05]],["Level",42],"The Powerpuff Girls","series.The Powerpuff Girls"],["zspr_homer","magic_powder",4,[["MaxHp",10.0],["Luck",0.3],["MoveSpeed",-0.15],["Might",-0.1]],["Shop",1500],"The Simpsons","series.The Simpsons"],["zspr_ned_flanders","sword",4,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Shop",8000],"The Simpsons","series.The Simpsons"],["zspr_steamedhams","magic_powder",4,[["Luck",0.26],["Might",0.15],["Cooldown",0.15]],["Slain","arrghus"],"The Simpsons","series.The Simpsons"],["zspr_finn","sword",4,[["Might",0.15],["MoveSpeed",0.05],["Luck",-0.3],["MaxHp",-10.0]],["Bosses",35],"Adventure Time","series.Adventure Time"],["zspr_princess_bubblegum","byrna",4,[["Might",0.1],["Magnet",0.4],["Growth",-0.15],["MaxHp",-5.0]],["Slain","zol"],"Adventure Time","series.Adventure Time"],["zspr_ignignokt","bow",4,[["Speed",0.35],["Cooldown",-0.03],["Might",0.1],["MaxHp",-15.0]],["Shop",1000],"Aqua Teen Hunger Force","series.Aqua Teen Hunger Force"],["zspr_meatwad","bees",4,[["MaxHp",15.0],["Regen",0.2],["Growth",-0.15],["Might",-0.1]],["Shop",4000],"Aqua Teen Hunger Force","series.Aqua Teen Hunger Force"],["zspr_future_trunks","sword",4,[["Might",0.1],["MoveSpeed",0.15],["Armor",-2.0],["MaxHp",-10.0]],["Win","desert"],"Dragon Ball","series.Dragon Ball"],["zspr_vegeta","fire_rod",4,[["Might",0.1],["Growth",0.1],["Luck",-0.25],["MaxHp",-10.0]],["Slain","soldier_red"],"Dragon Ball","series.Dragon Ball"],["zspr_dipper","lantern",4,[["Growth",0.15],["Luck",0.3],["Might",-0.2]],["Kills",20000],"Gravity Falls","series.Gravity Falls"],["zspr_grunclestan","hammer",4,[["Luck",0.26],["Magnet",0.24],["MaxHp",5.0],["Growth",-0.1],["Might",-0.1]],["Kills",130000],"Gravity Falls","series.Gravity Falls"],["zspr_deadpool_mythic","sword",4,[["Regen",0.3],["Might",0.15],["Armor",-3.0],["MaxHp",-5.0]],["Slain","octorok"],"Marvel","series.Marvel"],["zspr_deadpool","bow",4,[["Regen",0.2],["Cooldown",-0.03],["MaxHp",10.0],["Armor",-3.0],["Might",-0.1]],["Shop",12500],"Marvel","series.Marvel"],["zspr_porg_knight","hammer",4,[["Speed",0.4],["Cooldown",-0.04],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Bosses",50],"Star Wars","series.Star Wars"],["stormtrooper","bow",4,[["Armor",2.0],["Cooldown",-0.04],["MaxHp",5.0],["Luck",-0.25],["Might",-0.15]],["Shop",2500],"Star Wars","series.Star Wars"],["zspr_branch","cane_of_somaria",4,[["Armor",4.0],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Shop",1000],"Trolls","series.Trolls"],["zspr_poppy","sword",4,[["Area",0.1],["Growth",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",38],"Trolls","series.Trolls"],["zspr_aggretsuko","ocarina",4,[["Might",0.1],["Area",0.1],["Armor",-2.0],["MaxHp",-10.0]],["Shop",3000],"Aggretsuko","series.misc"],["zspr_angry_video_game_nerd","bow",4,[["Cooldown",-0.04],["Speed",0.4],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Level",31],"Angry Video Game Nerd","series.misc"],["zspr_bananas_in_pyjamas","hammer",4,[["Speed",0.35],["Armor",4.0],["DashCooldown",0.25],["MaxHp",-10.0]],["Slain","keese"],"Bananas in Pyjamas","series.misc"],["zspr_bobross","magic_powder",4,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Kills",4200],"Bob Ross","series.misc"],["zspr_clifford","hammer",4,[["MaxHp",5.0],["Area",0.1],["MoveSpeed",-0.1],["Might",-0.1]],["Kills",1600],"Clifford","series.misc"],["zspr_batman","boomerang",4,[["Armor",4.0],["DashCooldown",-0.25],["Magnet",-0.3],["MaxHp",-10.0]],["Slain","pengator"],"DC","series.misc"],["zspr_garfield","hammer",4,[["MaxHp",10.0],["Regen",0.3],["MoveSpeed",-0.1],["Might",-0.1]],["Level",28],"Garfield","series.misc"],["zspr_katsura","bees",4,[["Duration",0.25],["Might",0.1],["Cooldown",0.15]],["Bosses",19],"Gintama","series.misc"],["zspr_hello_kitty","bees",4,[["Luck",0.26],["Regen",0.2],["MaxHp",10.0],["Might",-0.2]],["Bosses",5],"Hello Kitty","series.misc"],["zspr_littlepony","byrna",4,[["Duration",0.3],["Luck",0.3],["Growth",-0.15],["MaxHp",-5.0]],["Win","ice_lake"],"My Little Pony","series.misc"],["zspr_luffy","hookshot",4,[["MaxHp",10.0],["Might",0.05],["Growth",-0.15],["Cooldown",0.05]],["Kills",600],"One Piece","series.misc"],["zspr_saitama","hammer",4,[["Might",0.1],["Armor",3.0],["Growth",-0.15],["MaxHp",-5.0]],["Kills",1400],"One-Punch Man","series.misc"],["luxo","lantern",4,[["Area",0.15],["MoveSpeed",0.05],["Might",-0.2]],["Shop",25000],"Pixar","series.misc"],["zspr_power_ranger","sword",4,[["Regen",0.25],["Duration",0.3],["MaxHp",5.0],["Area",-0.2]],["Shop",4000],"Power Rangers","series.misc"],["zspr_rick","bow",4,[["Growth",0.2],["Cooldown",-0.03],["MaxHp",-15.0]],["Win","hyrule_field"],"Rick and Morty","series.misc"],["zspr_rocko","cane_of_somaria",4,[["Luck",0.26],["Regen",0.2],["MaxHp",10.0],["Might",-0.2]],["Slain","hardhat"],"Rocko's Modern Life","series.misc"],["zspr_sailormoon","boomerang",4,[["Luck",0.26],["Duration",0.35],["Armor",-2.0],["MaxHp",-10.0]],["Slain","tektite"],"Sailor Moon","series.misc"],["zspr_kenny_mccormick","bees",4,[["Growth",0.25],["Regen",0.2],["MaxHp",-15.0]],["Shop",5000],"South Park","series.misc"],["zspr_spongebob","bees",4,[["Regen",0.2],["Luck",0.26],["MaxHp",10.0],["Might",-0.2]],["Shop",8000],"SpongeBob SquarePants","series.misc"],["zspr_garnet","bees",4,[["Regen",0.2],["Growth",0.25],["MaxHp",-15.0]],["Shop",1000],"Steven Universe","series.misc"],["zspr_asuna","sword",4,[["Cooldown",-0.04],["MoveSpeed",0.2],["MaxHp",-15.0]],["Win","swamp"],"Sword Art Online","series.misc"],["zspr_tmnt","sword",4,[["Armor",4.0],["DashCooldown",-0.25],["Luck",-0.3],["MaxHp",-10.0]],["Shop",12500],"Teenage Mutant Ninja Turtles","series.misc"],["asmongold","hammer",5,[["Growth",0.1],["Might",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Bosses",50],"Twitch","series.misc"],["zspr_arcane","byrna",5,[["Growth",0.2],["Regen",0.3],["Might",-0.2]],["Bosses",139],"","series.misc"],["zspr_astronaut","bow",5,[["Luck",0.26],["Regen",0.2],["MaxHp",10.0],["Might",-0.2]],["Kills",2400],"","series.misc"],["zspr_bewp","cane_of_somaria",5,[["MoveSpeed",0.15],["Speed",0.4],["Cooldown",0.15]],["Shop",15000],"","series.misc"],["zspr_birb","sword",5,[["Armor",4.0],["Area",0.05],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",26],"","series.misc"],["zspr_broccoli","bees",5,[["Speed",0.35],["Duration",0.35],["Area",-0.2]],["Shop",2000],"","series.misc"],["zspr_carlsagan42","fire_rod",5,[["Cooldown",-0.04],["Luck",0.3],["MaxHp",5.0],["Speed",-0.2],["Might",-0.15]],["Slain","zazak"],"","series.misc"],["zspr_chibity","ice_rod",5,[["Might",0.1],["Armor",3.0],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",3000],"","series.misc"],["zspr_chrizzz","sword",5,[["Armor",3.0],["Magnet",0.32],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Shop",20000],"","series.misc"],["zspr_cinna","fire_rod",5,[["Area",0.1],["Might",0.1],["Speed",-0.3],["MaxHp",-10.0]],["Level",24],"","series.misc"],["zspr_cursor","cane_of_somaria",5,[["Armor",4.0],["Luck",0.3],["Might",-0.2]],["Bosses",72],"","series.misc"],["zspr_d_owls","byrna",5,[["Armor",4.0],["DashCooldown",-0.25],["Luck",-0.3],["MaxHp",-10.0]],["Kills",74000],"","series.misc"],["zspr_dark_panda","hookshot",5,[["Regen",0.3],["Magnet",0.4],["MaxHp",5.0],["DashCooldown",0.2],["Might",-0.15]],["Level",49],"","series.misc"],["zspr_darkswatchy","bees",5,[["Regen",0.2],["Cooldown",-0.03],["MaxHp",10.0],["Speed",-0.25],["Might",-0.15]],["Shop",4000],"","series.misc"],["zspr_deadrock","sword",5,[["Speed",0.4],["Growth",0.15],["Area",-0.2]],["Level",33],"","series.misc"],["zspr_drake","bombs",5,[["Duration",0.3],["Might",0.1],["Area",-0.2]],["Slain","armos_knight"],"","series.misc"],["zspr_eggplant","sword",5,[["Regen",0.3],["Cooldown",-0.04],["MaxHp",10.0],["Growth",-0.15],["Might",-0.1]],["Slain","crow"],"","series.misc"],["zspr_emosaru","hookshot",5,[["Cooldown",-0.04],["Armor",2.0],["MaxHp",5.0],["Might",-0.2]],["Win","thieves_town"],"","series.misc"],["zspr_finny_bear","ice_rod",5,[["Cooldown",-0.04],["Luck",0.3],["MaxHp",5.0],["Speed",-0.2],["Might",-0.15]],["Level",45],"","series.misc"],["zspr_flavor_guy","sword",5,[["Duration",0.3],["DashCooldown",-0.25],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",51],"","series.misc"],["zspr_fish_floodgate","fire_rod",5,[["Might",0.1],["Duration",0.25],["DashCooldown",0.25],["MaxHp",-10.0]],["Bosses",28],"","series.misc"],["zspr_gamer","sword",5,[["DashCooldown",-0.3],["Luck",0.3],["MaxHp",5.0],["Area",-0.2]],["Shop",15000],"","series.misc"],["zspr_garomaster","bow",5,[["Regen",0.2],["Cooldown",-0.03],["MaxHp",10.0],["DashCooldown",0.2],["Might",-0.15]],["Slain","archer"],"","series.misc"],["zspr_gliitchwiitch","fire_rod",5,[["Speed",0.4],["Growth",0.15],["Might",-0.2]],["Bosses",31],"","series.misc"],["zspr_gobli","ice_rod",5,[["Growth",0.1],["Armor",3.0],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Level",30],"","series.misc"],["zspr_goose","ocarina",5,[["MoveSpeed",0.2],["Luck",0.26],["Armor",-2.0],["MaxHp",-10.0]],["Bosses",129],"","series.misc"],["zspr_grandpoobear","magic_powder",5,[["Growth",0.2],["Regen",0.3],["Speed",-0.25],["MaxHp",-10.0]],["Win","hyrule_field"],"","series.misc"],["zspr_guiz","sword",5,[["MoveSpeed",0.2],["Luck",0.3],["Area",-0.2]],["Bosses",64],"","series.misc"],["zspr_hanna","sword",5,[["Area",0.1],["Duration",0.2],["Might",-0.2]],["Slain","popo"],"","series.misc"],["zspr_hotdog","bees",5,[["Regen",0.3],["Armor",3.0],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Kills",98000],"","series.misc"],["zspr_ibazly","ice_rod",5,[["Speed",0.35],["MoveSpeed",0.2],["Area",-0.2]],["Slain","lynel_king"],"","series.misc"],["zspr_jasp","bombs",5,[["Magnet",0.32],["Speed",0.25],["MaxHp",5.0],["Might",-0.2]],["Shop",10000],"","series.misc"],["zspr_jogurt","ice_rod",5,[["Regen",0.2],["DashCooldown",-0.2],["MaxHp",10.0],["Speed",-0.3],["Might",-0.15]],["Bosses",150],"","series.misc"],["zspr_ketchup","bombs",5,[["Luck",0.3],["Cooldown",-0.04],["MaxHp",5.0],["Might",-0.2]],["Bosses",4],"","series.misc"],["zspr_king_gothalion","bees",5,[["MoveSpeed",0.2],["Might",0.05],["Growth",-0.15],["MaxHp",-5.0]],["Bosses",39],"","series.misc"],["zspr_kore8","hookshot",5,[["MoveSpeed",0.2],["Luck",0.26],["Speed",-0.3],["MaxHp",-10.0]],["Bosses",22],"","series.misc"],["zspr_kriv","fire_rod",5,[["MoveSpeed",0.15],["Duration",0.2],["DashCooldown",0.2],["MaxHp",-10.0]],["Shop",20000],"","series.misc"],["zspr_luna_maindo","byrna",5,[["Area",0.1],["DashCooldown",-0.3],["Cooldown",0.14]],["Slain","stalfos"],"","series.misc"],["zspr_maplequeen","hammer",5,[["Speed",0.4],["Regen",0.3],["MaxHp",5.0],["MoveSpeed",-0.1],["Might",-0.1]],["Slain","agahnim"],"","series.misc"],["zspr_cat","sword",5,[["Area",0.1],["Duration",0.2],["Growth",-0.15],["MaxHp",-5.0]],["Shop",15000],"","series.misc"],["zspr_matthias","boomerang",5,[["Luck",0.26],["Regen",0.2],["MaxHp",10.0],["DashCooldown",0.25],["Might",-0.15]],["Level",43],"","series.misc"],["zspr_mew","boomerang",5,[["Duration",0.3],["MoveSpeed",0.1],["Growth",-0.15],["MaxHp",-5.0]],["Win","pyramid"],"","series.misc"],["zspr_mouse","sword",5,[["Magnet",0.32],["Luck",0.26],["MaxHp",5.0],["MoveSpeed",-0.15],["Might",-0.1]],["Slain","rope"],"","series.misc"],["zspr_ms_paintdog","bow",5,[["Armor",4.0],["Speed",0.35],["DashCooldown",0.25],["MaxHp",-10.0]],["Shop",5000],"","series.misc"],["zspr_neosad","bow",5,[["Luck",0.3],["Magnet",0.24],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Slain","vitreous"],"","series.misc"],["zspr_quadbanger","bees",5,[["Might",0.15],["Cooldown",-0.04],["Area",-0.2]],["Win","pyramid"],"","series.misc"],["zspr_remus_ruldufus_black","sword",5,[["Duration",0.3],["Growth",0.1],["Area",-0.2]],["Slain","lynel"],"","series.misc"],["zspr_scholar","fire_rod",5,[["Cooldown",-0.03],["Armor",3.0],["MaxHp",5.0],["DashCooldown",0.25],["Might",-0.15]],["Win","lost_woods"],"","series.misc"],["zspr_sevens1ns","ice_rod",5,[["Area",0.15],["Cooldown",-0.03],["Might",-0.2]],["Kills",2100],"","series.misc"],["zspr_shadowsaku","bees",5,[["Might",0.1],["Duration",0.25],["Speed",-0.3],["MaxHp",-10.0]],["Win","thieves_town"],"","series.misc"],["zspr_sighn_waive","fire_rod",5,[["Magnet",0.32],["Speed",0.25],["MaxHp",5.0],["Might",-0.2]],["Level",56],"","series.misc"],["zspr_skunk","magic_powder",5,[["Area",0.1],["Duration",0.2],["Luck",-0.3],["MaxHp",-10.0]],["Shop",12500],"","series.misc"],["zspr_snes_controller","cane_of_somaria",5,[["MoveSpeed",0.15],["Armor",3.0],["Area",-0.2]],["Kills",3200],"","series.misc"],["zspr_sodacan","cane_of_somaria",5,[["Might",0.15],["Regen",0.3],["Luck",-0.2],["MaxHp",-10.0]],["Shop",3000],"","series.misc"],["zspr_squirrel","bees",5,[["Speed",0.35],["Duration",0.3],["Growth",-0.15],["MaxHp",-5.0]],["Kills",1000],"","series.misc"],["zspr_stick_man","bees",5,[["MoveSpeed",0.15],["Magnet",0.32],["Growth",-0.15],["MaxHp",-5.0]],["Bosses",7],"","series.misc"],["zspr_swatchy","byrna",5,[["Armor",4.0],["Area",0.05],["Speed",-0.25],["MaxHp",-10.0]],["Win","thieves_town"],"","series.misc"],["zspr_tasbot","bow",5,[["Regen",0.3],["Growth",0.2],["DashCooldown",0.2],["MaxHp",-10.0]],["Shop",20000],"","series.misc"],["zspr_teatime","cane_of_somaria",5,[["Magnet",0.32],["Might",0.1],["MoveSpeed",-0.15],["MaxHp",-5.0]],["Bosses",5],"","series.misc"],["zspr_tgh","sword",5,[["Regen",0.3],["Speed",0.4],["MaxHp",5.0],["Luck",-0.2],["Might",-0.15]],["Shop",8000],"","series.misc"],["zspr_professor","sword",5,[["Luck",0.26],["Area",0.15],["DashCooldown",0.3],["MaxHp",-10.0]],["Shop",1000],"","series.misc"],["zspr_pug","bow",5,[["Duration",0.4],["Cooldown",-0.04],["Area",-0.2]],["Bosses",7],"","series.misc"],["zspr_thinkdorm","bow",5,[["Armor",4.0],["Speed",0.35],["Might",-0.2]],["Kills",12000],"","series.misc"],["zspr_thomcrow","byrna",5,[["Growth",0.1],["Area",0.1],["Speed",-0.25],["MaxHp",-10.0]],["Shop",1000],"","series.misc"],["zspr_two_faced","bees",5,[["Luck",0.26],["Duration",0.35],["Might",-0.2]],["Win","hyrule_castle"],"","series.misc"],["zspr_vera","cane_of_somaria",5,[["Regen",0.2],["MoveSpeed",0.15],["MaxHp",5.0],["Speed",-0.25],["Might",-0.15]],["Kills",3700],"","series.misc"],["zspr_zandra","sword",5,[["Speed",0.4],["DashCooldown",-0.2],["MaxHp",5.0],["Luck",-0.3],["Might",-0.15]],["Shop",12500],"","series.misc"],["zspr_zebraunicorn","ice_rod",5,[["Growth",0.25],["Regen",0.2],["Area",-0.2]],["Kills",1800],"","series.misc"],["zspr_zeck","bombs",5,[["Regen",0.3],["Duration",0.25],["MaxHp",5.0],["DashCooldown",0.2],["Might",-0.15]],["Shop",8000],"","series.misc"]],"loop":[3.561219,28.176],"bosses":[["hinox",[["hyrule_field",0,2400.0]],[["bomb","shot_bomb"],["charge",null],["summon","soldier_blue"]],[["weapons","slingshot"],["chars","zspr_outlinelink"],["chars","dq_dwarf"]],2.0,0],["armos_knight",[["hyrule_field",1,4500.0],["dark_palace",0,5500.0]],[["leap",null],["summon","soldier_blue"]],[["items","pendant_courage"],["chars","zspr_drake"]],2.0,0],["stalfos_knight",[["desert",0,3000.0]],[["leap",null],["ring","shot_bone"],["summon","stalfos"],["charge",null]],[["chars","zspr_minish_link"]],2.0,0],["lanmola",[["desert",1,6000.0],["swamp",0,6500.0]],[["burrow",null],["ring","shot_lanmola_rock"],["summon","vulture"]],[["weapons","roc_feather"],["items","pendant_wisdom"],["chars","zspr_pete"]],2.0,0],["lynel_king",[["death_mountain",0,3800.0]],[["fan","shot_lynel_fire"],["charge",null],["ring","shot_lynel_fire"],["summon","lynel"]],[["chars","zspr_ibazly"]],2.2,0],["moldorm",[["death_mountain",1,7500.0],["lost_woods",0,7500.0]],[["charge",null],["summon","tektite"]],[["weapons","ocarina"],["items","magic_mirror"],["chars","zspr_gbc_link"]],2.2,0],["flail_knight",[["hyrule_castle",0,4500.0]],[["flail","shot_iron_ball"],["summon","soldier_red"],["fan","shot_iron_ball"]],[["chars","kirby_falcon"]],2.2,0],["agahnim",[["hyrule_castle",1,9000.0]],[["teleport",null],["fan","shot_energy_ball"],["bolt","shot_energy_ball"],["summon","stalfos"],["ring","shot_energy_ball"]],[["weapons","din_fire"],["chars","simon"],["chars","zspr_maplequeen"]],2.0,0],["helmasaur_king",[["dark_palace",1,10500.0],["thieves_town",0,9000.0]],[["fan","shot_helm_fire"],["burst","shot_helm_fire"],["summon","soldier_green"]],[["weapons","lantern"],["chars","zspr_ema_skye"]],2.0,0],["arrghus",[["swamp",1,12000.0]],[["ring","shot_arrgi"],["leap",null],["fan","shot_arrgi"],["summon","popo"]],[["fusions","powder_keg"],["weapons","gust_jar"],["chars","zspr_arrghus"],["chars","sea_zora"],["chars","zspr_steamedhams"]],2.0,0],["mothula",[["lost_woods",1,13500.0]],[["fan","shot_moth_ring"],["ring","shot_moth_ring"],["charge",null],["summon","keese"]],[["items","pendant_power"],["chars","skull_kid"],["chars","zspr_selan"]],2.0,0],["blind",[["thieves_town",1,15500.0]],[["ring","shot_blind"],["fan","shot_blind"],["summon","keese"],["halves",null]],[["chars","zspr_headlesslink"],["chars","toon_link"]],2.0,0],["vitreous",[["ice_lake",0,10000.0]],[["ring","shot_eye"],["bolt","shot_eye"],["leap",null],["fan","shot_eye"],["summon","vulture"]],[["chars","sheik"],["chars","zspr_vitreous"],["chars","zspr_neosad"]],2.0,0],["kholdstare",[["ice_lake",1,18000.0]],[["rain","shot_kholdstare_ice"],["fan","shot_kholdstare_ice"],["charge",null],["summon","popo"],["halves",null]],[["items","moon_pearl"],["chars","zspr_kholdstare"],["chars","zspr_mariocappy"],["chars","vivi"]],2.5,0],["trinexx",[["pyramid",0,13000.0]],[["fan","shot_trinexx_fire"],["ring","shot_kholdstare_ice"],["summon","stalfos"],["ring","shot_trinexx_fire"],["fan","shot_kholdstare_ice"],["summon","lynel"]],[["chars","zspr_celes"]],3.0,0],["ganon",[["pyramid",1,26000.0]],[["ring","shot_fire_bat"],["teleport",null],["back","shot_trident"],["fan","shot_flame"],["leap",null],["summon","keese"]],[["fusions","master_sword"],["items","crystal"],["chars","link_gothic"],["chars","shadow_link"],["chars","zelda_gothic"],["chars","zspr_locke_merchant"]],3.5,0],["shadow_link",[["hyrule_field",2,2400.0],["desert",2,3000.0],["death_mountain",2,3800.0]],[["slash","sword"],["lunge","pegasus_boots"],["spin","combat_sword"],["phases","ic-heart"]],[],1.2,25000],["shadow_zelda",[["hyrule_castle",2,4500.0],["dark_palace",2,5500.0],["swamp",2,6500.0]],[["blaze","din_fire"],["thrust","sword"],["phases","ic-heart"]],[],1.4,50000],["kammy",[["lost_woods",2,7500.0],["thieves_town",2,9000.0],["ice_lake",2,10000.0]],[["spell","shot_kammy"],["fall","ic-leap"]],[["chars","koopa_bros"]],1.4,100000],["guardian_stalker",[["pyramid",2,13000.0]],[["laser","lens_of_truth"],["phases","ic-heart"]],[],2.2,150000],["gay_link",[["pyramid_wtf",2,13000.0]],[["slash","sword"],["lunge","pegasus_boots"],["spin","combat_sword"],["phases","ic-heart"]],[],1.8,676767],["mc_big_moblin",[["mc_hyrule_field",0,4500.0]],[["charge",null],["summon","mc_moblin"],["fan","shot_spear"]],[],2.2,0],["mc_big_chuchu",[["mc_hyrule_field",1,9000.0]],[["leap",null],["shock",null],["ring","mc_shot_chuchu"],["summon","mc_chuchu"]],[],2.2,0],["mc_big_puffstool",[["mc_minish_woods",0,5500.0]],[["ring","mc_shot_spore"],["leap",null],["breath","mc_shot_spore"],["summon","mc_puffstool_white"]],[],2.0,0],["mc_big_octorok",[["mc_minish_woods",1,10500.0]],[["fan","mc_shot_rock"],["inhale",null],["shatter","mc_shot_rock"],["charge",null],["summon","mc_octorok"],["ring","mc_shot_rock"]],[],2.2,0],["mc_big_spiked",[["mc_melari_mine",0,6500.0]],[["charge",null],["leap",null],["summon","mc_spiked"]],[],2.0,0],["mc_gleerok",[["mc_melari_mine",1,12000.0]],[["breath","mc_shot_fire"],["rain","mc_shot_rock"],["ring","mc_shot_fire"],["summon","mc_keese"]],[],2.2,0],["mc_big_moldworm",[["mc_castor_wilds",0,7500.0]],[["charge",null],["burrow",null],["ring","mc_shot_clod"],["summon","mc_leever"]],[],2.2,0],["mc_mazaal",[["mc_castor_wilds",1,13500.0]],[["fan","mc_shot_laser"],["breath","mc_shot_laser"],["summon","mc_stalfos"],["ring","mc_shot_laser"],["leap",null],["guard","mc_mazaal_red"]],[],2.2,0],["mc_gustaf",[["mc_royal_valley",0,9000.0]],[["ring","mc_shot_soul"],["teleport",null],["fan","mc_shot_soul"],["summon","mc_ghini_small"],["charge",null],["breath","mc_shot_soul"]],[],2.0,0],["mc_vaati",[["mc_royal_valley",1,15500.0]],[["fan","mc_shot_magic"],["teleport",null],["breath","mc_shot_magic"],["bolt","mc_shot_magic"],["summon","mc_keese"],["ring","mc_shot_magic"]],[],2.2,0],["mc_big_piranha",[["mc_wind_ruins",0,10000.0]],[["charge",null],["burrow",null],["ring","mc_shot_bubble"],["summon","mc_piranha"],["breath","mc_shot_bubble"]],[],2.0,0],["mc_gyorg",[["mc_wind_ruins",1,18000.0]],[["charge",null],["ring","mc_shot_bubble_red"],["summon","mc_larva"],["breath","mc_shot_bubble_red"],["fan","mc_shot_bubble_red"],["guard","mc_gyorg_male"]],[],2.4,0],["mc_vaati_reborn",[["mc_dark_castle",0,14000.0]],[["ring","mc_shot_flame"],["teleport",null],["fan","mc_shot_flame"],["breath","mc_shot_laser"],["guard","mc_vaati_eye"]],[],2.6,0],["mc_vaati_orb",[["mc_dark_castle",1,29000.0]],[["fan","mc_shot_volt"],["shock",null],["rain","mc_shot_dark"],["charge",null],["ring","mc_shot_volt"],["breath","mc_shot_volt"],["guard","mc_vaati_pearl"],["phases","ic-heart"]],[],3.0,0],["mc_keaton",[["mc_hyrule_field",2,4500.0],["mc_minish_woods",2,5500.0],["mc_melari_mine",2,6500.0]],[["slash","sword"],["lunge","pegasus_boots"],["spin","combat_sword"],["phases","ic-heart"]],[],1.3,60000],["mc_darknut_chief",[["mc_castor_wilds",2,7500.0],["mc_royal_valley",2,9000.0],["mc_wind_ruins",2,10000.0]],[["slash","sword"],["drill","master_sword"],["combo","combat_sword"],["phases","ic-heart"]],[],1.6,110000],["mc_keaton_silver",[["mc_dark_castle",2,14000.0]],[["slash","sword"],["lunge","pegasus_boots"],["gale","gust_jar"],["spin","combat_sword"],["phases","ic-heart"]],[],1.5,160000],["deku_baba_big",[["inside_deku",0,5500.0]],[["charge",null],["ring","shot_deku_nut"],["summon","deku_baba"],["burrow",null]],[],2.0,0],["gohma",[["inside_deku",1,10500.0]],[["charge",null],["leap",null],["summon","gohma_larva"],["breath","shot_deku_nut"]],[],2.4,0]],"beasts":[["rat",6.0,0.5,"Chase",[["chars","zspr_santalink"],["chars","zspr_rat"]]],["keese",6.0,0.5,"Flutter",[["chars","zspr_bananas_in_pyjamas"]]],["popo",8.0,0.5,"Wander",[["chars","zspr_popoi"],["chars","zspr_hanna"]]],["rope",10.0,1.0,"Charger",[["chars","zspr_mouse"]]],["crow",10.0,1.0,"Charger",[["chars","zspr_eggplant"]]],["vulture",14.0,1.0,"Flutter",[["chars","zspr_navirou"]]],["octorok",16.0,1.0,"Shooter",[["chars","zspr_deadpool_mythic"]]],["soldier_green",18.0,1.0,"Chase",[["chars","zspr_moosh"]]],["zol",20.0,1.0,"Hop",[["chars","zspr_princess_bubblegum"]]],["hyu",30.0,0.8,"Chase",[]],["tektite",26.0,1.0,"Hop",[["chars","zspr_sailormoon"]]],["archer",26.0,1.0,"Shooter",[["chars","zspr_garomaster"]]],["chain_chomp",30.0,1.0,"Charger",[]],["ropa",30.0,1.0,"Hop",[["chars","zspr_linktuniccolor"]]],["bari",24.0,1.5,"Flutter",[["chars","zspr_cadence"]]],["buzz_blob",30.0,1.5,"Wander",[["chars","zspr_adol"]]],["stalfos",34.0,1.35,"Charger",[["chars","zspr_stalfos"],["chars","zspr_luna_maindo"]]],["zora",35.0,1.5,"Shooter",[["chars","zspr_piranha_plant"]]],["hyrulean_knight_green",42.0,1.4,"Charger",[]],["soldier_red",40.0,1.5,"Shooter",[["chars","zspr_vegeta"]]],["snapdragon",40.0,1.5,"Hop",[["chars","zspr_bigkey"]]],["pengator",40.0,1.5,"Charger",[["chars","zspr_batman"]]],["soldier_blue",42.0,1.5,"Chase",[["chars","zspr_twilightprincesszelda"]]],["hardhat",64.0,1.0,"Chase",[["chars","zspr_hardhat_beetle"],["chars","zspr_rocko"]]],["kodongo",45.0,1.5,"Shooter",[["chars","zspr_cirno"]]],["moblin",48.0,1.5,"Shooter",[["chars","zspr_moblin"],["chars","zspr_toad"]]],["hyrulean_knight_blue",48.0,1.5,"Charger",[]],["force_gem_knight",50.0,1.5,"Charger",[["chars","crusader"]]],["zazak",50.0,1.5,"Shooter",[["chars","zspr_carlsagan42"]]],["hyrulean_knight_red",54.0,1.6,"Charger",[]],["lynel",90.0,2.0,"Shooter",[["chars","zspr_lynel_botw"],["chars","zspr_remus_ruldufus_black"]]],["gibdo",90.0,2.0,"Chase",[["chars","gengar"],["chars","zspr_dekar"]]],["eyegore",110.0,2.0,"Charger",[["chars","zspr_rover"]]],["bobomb",6.0,0.0,"Wander",[]],["boo",30.0,0.0,"Flee",[["chars","zspr_boo"],["chars","zspr_boo_two"]]]],"dlc":{"maps":["mc_hyrule_field","mc_minish_woods","mc_melari_mine","mc_castor_wilds","mc_royal_valley","mc_wind_ruins","mc_dark_castle"],"beasts":[["mc_peahat",6.0,0.5,"Flutter",[]],["mc_beetle",6.0,0.5,"Chase",[]],["mc_pesto",6.0,0.5,"Flutter",[]],["mc_leever",6.0,0.5,"Chase",[]],["mc_keese",8.0,0.5,"Flutter",[]],["mc_crow",10.0,1.0,"Charger",[]],["mc_leever_blue",10.0,1.0,"Charger",[]],["mc_pesto_blue",14.0,1.0,"Flutter",[]],["mc_ghini",30.0,0.0,"Flee",[]],["mc_chuchu",18.0,1.0,"Chase",[]],["mc_tektike",20.0,1.0,"Hop",[]],["mc_lakitu",30.0,0.8,"Chase",[]],["mc_octorok",26.0,1.0,"Shooter",[]],["mc_tektike_blue",26.0,1.0,"Hop",[]],["mc_eyegore",30.0,1.0,"Charger",[]],["mc_rollobite",30.0,1.0,"Chase",[]],["mc_moldorm",30.0,1.0,"Wander",[]],["mc_wisp",24.0,1.5,"Flutter",[]],["mc_spark",30.0,1.5,"Wander",[]],["mc_chuchu_red",34.0,1.35,"Hop",[]],["mc_puffstool_white",34.0,1.35,"Charger",[]],["mc_bobomb",34.0,1.35,"Charger",[]],["mc_stalfos",34.0,1.35,"Charger",[]],["mc_wisp_blue",35.0,1.5,"Shooter",[]],["mc_rupee_like",48.0,1.2,"Chase",[]],["mc_ghini_pink",40.0,1.5,"Flutter",[]],["mc_piranha",40.0,1.5,"Charger",[]],["mc_moblin",42.0,1.5,"Charger",[]],["mc_spiked",42.0,1.5,"Chase",[]],["mc_stalfos_red",42.0,1.5,"Charger",[]],["mc_slug",64.0,1.0,"Chase",[]],["mc_like_like",64.0,1.0,"Chase",[]],["mc_deku",45.0,1.5,"Shooter",[]],["mc_moblin_blue",48.0,1.5,"Charger",[]],["mc_guard_blue",48.0,1.5,"Charger",[]],["mc_guard_gold",50.0,1.5,"Charger",[]],["mc_ghini_small",50.0,1.5,"Hop",[]],["mc_darknut_blue",50.0,1.5,"Charger",[]],["mc_acrobandits",60.0,1.5,"Chase",[]],["mc_floormaster",90.0,2.0,"Charger",[]],["mc_puffstool",110.0,2.0,"Charger",[]],["mc_darknut",110.0,2.0,"Charger",[]]]},"tree":{"maps":["inside_deku"],"beasts":[["deku_flyer",10.0,0.7,"Flutter",[]],["gohma_larva",12.0,0.8,"Chase",[]],["mad_scrub",22.0,1.0,"Charger",[]],["like_like",30.0,1.0,"Charger",[]],["deku_baba",34.0,1.4,"Hop",[]],["deku_scrub",40.0,1.2,"Shooter",[]],["deku_guard",54.0,1.6,"Shooter",[]]]},"places":{"mc_acrobandits":[0,0,19,85],"hyrulean_knight_blue":[76,0,42,58],"hyrulean_knight_green":[244,0,42,58],"hyrulean_knight_red":[0,85,41,58],"mc_mazaal_red":[164,85,50,50],"mc_gyorg_male":[0,143,62,47],"like_like":[248,143,32,44],"shot_trident":[0,190,44,44],"mc_moldorm":[176,190,16,41],"mc_moblin":[240,190,28,38],"mc_moblin_blue":[352,190,28,38],"soldier_blue":[0,234,22,38],"soldier_green":[88,234,22,38],"mc_darknut":[176,234,40,35],"mc_darknut_blue":[336,234,40,35],"deku_guard":[0,272,28,34],"mc_lakitu":[112,272,26,34],"mc_guard_blue":[216,272,22,33],"mc_guard_gold":[304,272,22,33],"deku_baba":[392,272,16,32],"mc_eyegore":[0,306,32,32],"moblin":[128,306,16,32],"force_gem_knight":[192,306,26,31],"mc_floormaster":[296,306,32,30],"mc_shot_rock":[0,338,31,30],"deku_scrub":[124,338,18,29],"mc_stalfos":[196,338,28,29],"mc_stalfos_red":[308,338,28,29],"soldier_red":[420,338,22,28],"archer":[0,368,22,27],"gibdo":[88,368,16,26],"lynel":[152,368,22,26],"stalfos":[240,368,16,26],"eyegore":[304,368,22,25],"gohma_larva":[0,395,52,25],"mc_ghini_pink":[208,395,22,25],"mc_rupee_like":[296,395,19,25],"zazak":[372,395,21,25],"bobomb":[0,420,16,24],"deku_flyer":[64,420,30,24],"mc_pesto":[184,420,30,24],"mc_pesto_blue":[304,420,30,24],"mc_piranha":[424,420,19,24],"ropa":[0,444,23,24],"zora":[92,444,16,24],"mc_ghini":[156,444,22,23],"mc_ghini_small":[244,444,22,23],"mc_larva":[332,444,22,23],"hardhat":[420,444,16,22],"mc_deku":[0,468,12,22],"mc_like_like":[48,468,16,22],"mc_shot_magic":[112,468,22,22],"mc_shot_volt":[200,468,22,22],"pengator":[288,468,16,22],"mad_scrub":[352,468,13,21],"mc_slug":[404,468,16,21],"mc_spiked":[0,490,21,21],"snapdragon":[84,490,24,21],"buzz_blob":[180,490,13,20],"mc_puffstool":[232,490,18,20],"mc_puffstool_white":[304,490,18,20],"boo":[376,490,20,19],"mc_chuchu":[456,490,14,19],"mc_chuchu_red":[0,511,14,19],"mc_peahat":[56,511,20,19],"mc_leever":[136,511,16,18],"mc_leever_blue":[200,511,16,18],"mc_rollobite":[264,511,14,18],"mc_shot_soul":[320,511,18,18],"mc_wisp":[392,511,18,18],"mc_wisp_blue":[0,530,18,18],"hyu":[72,530,17,17],"kodongo":[140,530,15,17],"mc_bobomb":[200,530,13,17],"octorok":[252,530,16,17],"popo":[316,530,16,17],"tektite":[380,530,28,17],"chain_chomp":[0,548,16,16],"crow":[64,548,16,16],"mc_crow":[128,548,18,16],"mc_shot_fire":[200,548,16,16],"mc_shot_spore":[264,548,16,16],"mc_tektike":[328,548,22,16],"mc_vaati_pearl":[416,548,16,16],"rat":[0,564,12,16],"rope":[48,564,13,16],"shot_arrgi":[100,564,16,16],"shot_bone":[164,564,16,16],"shot_energy_ball":[228,564,16,16],"shot_eye":[292,564,16,16],"shot_flame":[356,564,15,16],"shot_helm_fire":[416,564,16,16],"shot_iron_ball":[0,580,16,16],"vulture":[64,580,32,16],"mc_octorok":[192,580,16,15],"mc_shot_chuchu":[256,580,14,15],"mc_shot_flame":[312,580,14,15],"mc_tektike_blue":[368,580,22,15],"keese":[0,596,16,14],"mc_shot_bubble":[64,596,13,14],"mc_shot_bubble_red":[116,596,14,14],"shot_bomb":[172,596,13,14],"shot_kholdstare_ice":[224,596,14,14],"zol":[280,596,14,14],"bari":[336,596,14,13],"mc_shot_dark":[392,596,13,13],"shot_fire_bat":[0,610,28,13],"mc_keese":[112,610,20,12],"mc_shot_laser":[192,610,12,12],"shot_moth_ring":[240,610,12,12],"shot_trinexx_fire":[288,610,12,12],"mc_spark":[336,610,10,11],"mc_beetle":[376,610,16,10],"mc_shot_clod":[440,610,16,10],"mc_vaati_eye":[0,623,10,10],"shot_kammy":[40,623,8,8],"shot_lanmola_rock":[72,623,8,8],"shot_blind":[104,623,7,7],"shot_lynel_fire":[132,623,16,7],"shot_deku_nut":[196,623,7,5],"shot_spear":[224,623,13,4]},"goods":{"items":[["pegasus_boots",[[["MoveSpeed",0.1],["DashCooldown",-0.12]],[["MoveSpeed",0.1],["DashCooldown",-0.12]],[["MoveSpeed",0.15],["DashCooldown",-0.16]]]],["heart_container",[[["MaxHp",10.0]],[["MaxHp",20.0],["Regen",0.15]],[["MaxHp",20.0],["Regen",0.15]]]],["power_glove",[[["Might",0.15]],[["Might",0.15]],[["Might",0.2]]]],["mirror_shield",[[["Armor",1.0]],[["Armor",2.0]],[["Armor",2.0]]]],["quiver",[[["Amount",1.0]],[["Speed",0.15]],[["Amount",1.0]]]],["half_magic",[[["Cooldown",-0.04]],[["Cooldown",-0.04]],[["Cooldown",-0.07]]]],["lamp",[[["Area",0.15]],[["Area",0.15]],[["Area",0.2]]]],["bug_net",[[["Magnet",0.5],["Duration",0.05]],[["Magnet",0.5],["Duration",0.1]],[["Magnet",0.75],["Duration",0.1]]]],["book_of_mudora",[[["Growth",0.12]],[["Growth",0.12]],[["Growth",0.16]]]],["mushroom",[[["Luck",0.15],["Growth",0.05]],[["Luck",0.15],["Growth",0.1]],[["Luck",0.2],["Growth",0.1]]]],["magic_cape",[[["Duration",0.15]],[["Duration",0.15]],[["Duration",0.2]]]],["flippers",[[["Speed",0.15],["MoveSpeed",0.05]],[["Speed",0.15],["MoveSpeed",0.05]],[["Speed",0.2],["MoveSpeed",0.05]]]],["bomb_bag",[[["Area",0.1],["Cooldown",-0.01]],[["Area",0.1],["Cooldown",-0.02]],[["Area",0.1],["Cooldown",-0.02]]]],["cucco",[[["Luck",0.1],["Magnet",0.3]],[["Luck",0.1],["Magnet",0.3]],[["Luck",0.15],["Magnet",0.4]]]]],"relics":[["apple",2,[["MaxHp",10.0]],0,0,50,null],["fighter_shield",2,[["Armor",2.0]],0,0,100,null],["magic_jar",2,[["Cooldown",-0.05],["Duration",0.1]],0,0,100,null],["rupee_pouch",2,[["Magnet",0.3]],0,0,150,null],["green_tunic",2,[["Growth",0.1]],0,0,150,null],["bottle",2,[["Regen",0.5]],0,0,400,null],["pendant_courage",0,[["Amount",1.0],["Might",0.3]],0,0,0,"hyrule_field"],["pendant_power",1,[["MaxHp",10.0],["Might",0.1]],0,0,0,"lost_woods"],["pendant_wisdom",1,[["Cooldown",-0.05],["Growth",0.2]],0,0,0,"desert"],["moon_pearl",1,[["MoveSpeed",0.1],["Armor",3.5]],0,0,0,"ice_lake"],["crystal",0,[["Amount",1.0],["Might",0.1],["Duration",0.4],["Luck",0.25]],0,0,0,"pyramid"],["magic_mirror",1,[["Area",0.1],["Duration",0.2]],0,0,0,"death_mountain"],["big_key",2,[["Luck",0.25],["Might",0.05]],0,0,0,null],["titan_mitt",0,[["Amount",1.0],["Might",0.2],["Armor",2.0]],0,0,0,null],["red_mail",1,[["Armor",4.0],["MaxHp",10.0],["MoveSpeed",-0.1]],0,0,0,null],["shovel",1,[["Magnet",0.45],["Growth",0.1]],0,0,0,null],["small_key",2,[["DashCooldown",-0.15],["MoveSpeed",0.05]],0,0,0,null],["golden_sword",2,[["Might",0.15],["Cooldown",0.05]],0,0,0,null],["fire_shield",0,[["Amount",1.0],["MaxHp",20.0],["Speed",0.1]],0,0,0,null],["lens_of_truth",2,[["Speed",0.15]],1,0,0,null],["kinstone",2,[["Might",0.05]],0,1,0,null],["element_earth",1,[["Armor",1.5],["MaxHp",15.0],["MoveSpeed",-0.05]],0,0,0,null],["element_water",1,[["Regen",0.5],["Duration",0.2]],0,0,0,null],["element_fire",0,[["Amount",1.0],["Might",0.25],["Area",0.2],["MaxHp",-10.0]],0,0,0,null],["element_wind",0,[["Amount",1.0],["MoveSpeed",0.1],["DashCooldown",-0.2],["Might",0.1],["Cooldown",-0.05]],0,0,0,null],["crystal_ball",0,[["Amount",1.0],["Area",0.2],["Might",0.05],["Cooldown",-0.05]],0,0,0,null],["emerald",1,[["Cooldown",-0.05],["Might",0.1],["Speed",0.3]],0,0,0,null]],"seals":[["seal_might",25,75],["seal_swarm",25,50],["seal_fury",25,75],["seal_haste",25,50],["seal_famine",25,75],["seal_negativity",25,75],["luck",0,0]],"trophies":[["wins",[1,10,50]],["stages",[1,5,10]],["bosses",[3,12,16]],["ganon",[0,0,1]],["master_sword",[0,0,1]],["difficulty",[1,2,3]],["score",[25000,100000,300000]],["kills",[1000,25000,250000]],["elites",[5,50,250]],["level",[20,40,70]],["characters",[10,50,430]],["fusions",[3,10,21]],["bestiary",[20,40,56]],["figurines",[5,25,56]],["relics",[3,8,27]],["wardrobe",[1,4,5]],["titles",[1,2,3]],["banked",[5000,50000,500000]],["chests",[25,250,1000]],["captured",[5,10,25]],["minish",[1,4,7]],["quest",[1,5,10]],["runs",[10,100,500]],["time",[3600,36000,90000]]]},"vt":"28c97f5e","vc":"bf27d5f3"};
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
    // ce calque de cette hauteur porte aussi le filtre de vieille tele
    const cv = $('#sky'), name = location.hash.slice(1).split('/')[0], tall = el('i.crt'), view = () => [innerWidth, Math.max(innerHeight, tall.offsetHeight)];
    cv.after(tall);
    let row = 3;
    const fit = ([w, h, s]) => {
      if (w) { cv.style.width = w + 'px'; cv.style.height = h + 'px'; row = s; }
      // une ligne par rangee du dessin, un nombre entier de points d'ecran : elles sont toutes pareilles
      const q = devicePixelRatio || 1;
      tall.style.setProperty('--row', Math.max(3, Math.round(row * q)) / q + 'px');
      tall.style.setProperty('--dot', Math.max(1, Math.round(q)) / q + 'px');
    };
    fit([]);
    const first = [name || 'game', calm, ...view()];
    let seen = String(view());
    let tell, held = [];
    if (cv.transferControlToOffscreen && window.Worker) {
      const w = new Worker('scene.js?v=abdc1477'), off = cv.transferControlToOffscreen();
      w.onmessage = (e) => fit(e.data);
      w.postMessage(['start', off, ...first], [off]);
      tell = (...m) => w.postMessage(m);
    } else {
      const s = el('script', { src: 'scene.js?v=abdc1477' });
      tell = (...m) => held.push(m);
      s.onload = () => { Decor.fit = fit; Decor.start(cv, ...first); tell = (f, ...a) => Decor[f](...a); held.forEach((m) => tell(...m)); };
      document.head.append(s);
    }
    let resized = 0, moved = 0;
    addEventListener('resize', () => { clearTimeout(resized); resized = setTimeout(() => { fit([]); if (seen !== (seen = String(view()))) tell('size', ...view()); }, 150); });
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
  let calls = 0;
  async function speak(code) {
    const call = ++calls;
    let texts;
    try { texts = await get(`i18n/${code}.json?v=${D.vt}`, true); } catch (e) { if (call !== calls) return; if (code !== 'en') return speak('en'); throw e; }
    if (call !== calls) return; // une autre langue a ete choisie pendant le chargement
    T = texts;
    lang = code;
    page.lang = code;
    $('#lang').value = code;
    for (const e of $$('[data-i]')) { const v = T.t[e.dataset.i]; if (v !== undefined) e.innerHTML = v; }
    for (const a of $$('.slots [data-w]')) $('span', a).textContent = T.foes[a.dataset.w] || T.w[a.dataset.w][0];
    for (const a of $$('[data-m]')) $('span', a).textContent = T.maps[a.dataset.m];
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
    const b = $('#music'), box = b.parentNode, dial = $('#volume'), FULL = 0.16;
    dial.value = keep.get('volume') || 50; // une valeur abimee est ramenee entre 0 et 100 par le curseur lui-meme
    let on = keep.get('music') !== 'off', vol = +dial.value || 50, cx = null, gain = null, src = null, hush = false;
    dial.value = on ? vol : 0;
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
    function fade(pace) {
      if (!src) return;
      const go = on && !hush && !document.hidden;
      gain.gain.setTargetAtTime(go ? FULL * dial.value / 100 : 0, cx.currentTime, pace || (go ? 0.5 : 0.12));
      clearTimeout(fade.wait);
      if (go) cx.resume(); else fade.wait = setTimeout(() => { if (!on || hush || document.hidden) cx.suspend(); }, 500);
    }
    function label() {
      const s = T ? T.b[on ? 'music_on' : 'music_off'] : '';
      b.setAttribute('aria-label', s); b.setAttribute('aria-pressed', on);
      b.firstElementChild.className = 'ic i-' + (on ? 'note' : 'mute');
      dial.setAttribute('aria-label', T ? T.b.music : '');
      dial.style.setProperty('--v', dial.value / 100);
      dial.nextElementSibling.textContent = dial.value + '\u00a0%';
    }
    // sur un iPhone, le son n'est permis qu'au doigt releve : on redemande a chaque geste, jusqu'a ce qu'il joue
    const GESTURES = ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown'], enough = () => GESTURES.forEach((n) => removeEventListener(n, first));
    const wait = () => GESTURES.forEach((n) => addEventListener(n, first, { passive: true }));
    function first(e) {
      if (e.target.closest && e.target.closest('#music')) return; // le bouton s'en charge
      if (!on) return enough();
      start();
      cx.resume().then(() => { if (cx.state === 'running') enough(); }, () => {});
    }
    wait();
    document.addEventListener('visibilitychange', () => fade());
    b.addEventListener('click', () => {
      if (!(on && !cx)) on = !on; // premier geste sur le bouton : la musique, attendue, commence
      keep.set('music', on ? 'on' : 'off');
      dial.value = on ? vol : 0;
      if (on) start();
      fade(); label();
    });
    dial.addEventListener('input', () => { // a zero, la musique est coupee ; le curseur la rallume
      on = dial.value > 0;
      keep.set('music', on ? 'on' : 'off');
      if (on) { wait(); start(); }
      fade(0.04); label();
    });
    dial.addEventListener('change', () => { if (on) keep.set('volume', vol = dial.value); });
    // le reglage se deroule au survol, au clavier ou au doigt, et se range des qu'on va ailleurs
    const open = (v) => box.classList.toggle('open', v);
    for (const n of ['pointerenter', 'focusin']) box.addEventListener(n, () => open(true));
    box.addEventListener('pointerleave', (e) => { if (e.pointerType === 'mouse' && !e.buttons) open(false); });
    box.addEventListener('focusout', (e) => { if (e.relatedTarget && !box.contains(e.relatedTarget)) open(false); });
    box.addEventListener('keydown', (e) => { if (e.key === 'Escape') { b.focus(); open(false); } });
    addEventListener('pointerdown', (e) => { if (!box.contains(e.target)) open(false); });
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
    for (const a of [weapons, fusions, foes]) a.stop(tab);
    if (tab === 'game') overture();
    const open = { weapons: weapons.open, fusions: fusions.open, chars: chars.open, foes: foes.open, items: goods.open, scores: scores.open, log: openLog }[tab];
    if (open && T) open(rest, again === true);
    if (jump) $(jump).scrollIntoView();
  }
  addEventListener('hashchange', route);

  async function openLog() {
    const box = $('#log-list'), code = lang;
    if (box.dataset.lang === code) return;
    try { box.innerHTML = await get(`i18n/${code}-log.html?v=${D.vt}`); box.dataset.lang = code; } catch (e) { box.textContent = say('failed'); }
  }

  // case demandee par l'adresse (#foes/rat, #items/quiver) : la page y descend
  let asked = '';
  function point(box, id) {
    for (const c of $$('[data-f]', box)) {
      const on = c.dataset.f === id;
      c.classList.toggle('here', on);
      if (on && asked !== id) c.scrollIntoView({ block: 'center', behavior: calm ? 'auto' : 'smooth' });
    }
    asked = id;
  }

  // choisir une arme, un boss ou un personnage change l'adresse, sans remplir l'historique du navigateur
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
    const box = from.closest('.lineup') || from.closest('.slots, .grid, .stages'), a = from.getBoundingClientRect(), mid = (r) => [r.left + r.width / 2, r.top + r.height / 2], [x, y] = mid(a);
    let best = null, score = 1e9;
    for (const l of $$('a', box)) {
      if (l === from) continue;
      const [u, v] = mid(l.getBoundingClientRect()), along = (u - x) * way[0] + (v - y) * way[1], off = Math.abs((u - x) * way[1]) + Math.abs((v - y) * way[0]);
      if (along > 4 && along + off * 3 < score) [best, score] = [l, along + off * 3];
    }
    if (best) { e.preventDefault(); best.focus(); if (!box.classList.contains('stages')) best.click(); }
  });

  // ---------------------------------------------------------------- bonus : « +10 % Puissance » ; coeurs : 10 points de vie chacun
  const amount = (k, v) => (v < 0 ? '\u2212' : '+') + (k === 'MaxHp' ? num(Math.abs(v) / 10) : /^(Armor|Amount|Regen)$/.test(k) ? num(Math.abs(v)) : num(Math.round(Math.abs(v) * 1000) / 10) + '\u00a0%');
  const stat = ([k, v]) => el('li.' + k + ((k === 'Cooldown' || k === 'DashCooldown' ? v < 0 : v > 0) ? '' : '.bad'), null, el('b', null, amount(k, v)), T.stats[k]);

  // ---------------------------------------------------------------- armes, fusions et boss : clip, zones touchees, fiche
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
    const box = $(`[data-kind=${kind}]`), video = $('video', box), sheet = $('.sheet', box), lair = $('.lair', box), list = $$('.slots:not(.recipes) [data-w]', box).map((a) => a.dataset.w), reeled = kind === 'foes' ? 'boss-' : '';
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

    const film = (w) => reeled + w + (zones && !reeled ? '-zones' : '');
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
      if (kind === 'foes') return duel(id, sheet, lair);
      const [name, about] = T.w[id], parts = [], up = kind === 'weapons' ? D.fusions.filter((f) => f[1] === id) : [];
      const link = (w) => el('a', { href: `#${mix[w] ? 'fusions' : 'weapons'}/${w}` }, it(w), el('span.gm', null, T.w[w][0])), thing = (i) => el('a', { href: '#items/' + i }, it(i), el('span.gm', null, T.i[i]));
      if (kind === 'fusions') {
        const { w, i } = mix[id];
        parts.push(el('div.merge', { 'aria-hidden': 'true' }, it(w), it(i), it(id)));
        parts.push(el('div.mix', null, el('span', null, say('of')), link(w), thing(i)));
      }
      for (const [f, , i] of up) parts.push(el('div.mix', null, el('span', null, say('fuse')), thing(i), link(f)));
      const p = el('p.say.gm'), box = el('input', { type: 'checkbox', checked: zones });
      box.addEventListener('change', () => {
        zones = box.checked; keep.set('zones', zones ? 'on' : 'off');
        const at = video.currentTime;
        if (video.readyState > 1) { g.imageSmoothingEnabled = true; g.drawImage(video, 0, 0, 480, 270); mosaic.n++; veil.hidden = false; }
        clip(at);
      });
      sheet.replaceChildren(
        el('header', null, el('span.slot', null, it(id)), el('h3.gm', null, name)), p, ...parts,
        D.locks[id] ? el('p.lock', null, ic('lock'), el('a', { href: '#foes/' + D.locks[id] }, say('locked', { a: T.foes[D.locks[id]] }))) : '',
        el('label.switch', null, box, el('i.box'), ic('zone'), el('span', null, say('zones'))));
      type(p, about);
    }
    async function open([want], again) {
      const next = list.includes(want) ? want : id || list[0];
      if (next === id && !again) return resume();
      const same = next === id;
      id = next;
      for (const a of $$('[data-w]', box)) { if (a.dataset.w === id) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); }
      const on = $('.slots [aria-current]', box), strip = on.closest('.slots');
      strip.scrollLeft = on.offsetLeft - (strip.clientWidth - on.offsetWidth) / 2; // telephone : une seule rangee
      if (video.getBoundingClientRect().bottom < 200) box.scrollIntoView({ behavior: calm ? 'auto' : 'smooth' }); // choisi dans les recettes, plus bas
      card();
      if (same && video.src) return resume();
      const mine = ++turn, cover = `clips/${reeled}${id}.webp?v=${D.vc}`, next2 = picture(cover);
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

  // ---------------------------------------------------------------- bestiaire : les boss, un par un, puis tous les monstres
  function foe(id, z) {
    const [x, y, w, h] = D.places[id];
    return el('i.foe', { 'aria-hidden': 'true', '--x': x, '--y': y, '--w': w, '--h': h, '--z': z || (Math.max(w, h) > 40 ? 1 : 2) });
  }
  const pic = (k, what) => (D.places[what] ? foe(what) : !what || what.startsWith('ic-') ? ic(what ? what.slice(3) : k) : it(what));
  const life = (hp) => el('span.nb', null, `${say('hp')} ${num(hp)}`), harm = (n) => el('span.nb', { title: say('harm') }, ic('heart'), num(n));
  function duel(id, sheet, lair) {
    const [, places, moves, won, hearts, points] = D.bosses.find((b) => b[0] === id);
    sheet.replaceChildren(el('header', null, el('span.slot', null, el('i.face.face-' + id)), el('div', null, el('h3.gm', null, T.foes[id]), harm(hearts))),
      el('div.mix.moves', null, el('span', null, say('moves')), moves.filter(([k]) => T.m[k]).map(([k, what]) => el('div', null, el('i.pic', null, pic(k, what)), el('span', null, T.m[k].replace('{s}', T.foes[what]))))),
      !points && !won.length ? '' : el('div.mix.won', null, el('span', null, say('gains')), points ? el('div', null, ic('star'), el('span.gm', null, say('points', { p: num(points) }).replace(/^¡|\s?[!！]$/g, ''))) : null,
        points ? el('div', null, it('rupee'), el('span.gm', null, say('refund').split(/\s?[:：]/)[0])) : null, won.map(([k, i]) => el('a', { href: `#${k}/${i}` }, k === 'chars' ? who(i) : it(i), el('span.gm', null, k === 'chars' ? T.chars[i] : k === 'items' ? T.r[i] : T.w[i][0])))));
    lair.replaceChildren(...places.map(([m, last, hp]) => el('div', null, el('img', { src: D.curtain.includes(m) ? 'img/curtain.png?v=63588d39' : `img/stage/${m}.webp?v=${D.vt}`, alt: '', width: 176, height: 99 }),
      el('div', null, el('h3.gm', null, T.maps[m]), el('span', null, say(['mini', 'last', 'guest'][last])), life(hp)))));
  }
  const foes = (() => {
    const bosses = arsenal('foes'), herds = $$('.beasts');
    // les petits monstres sont grossis davantage : tous se voient aussi bien
    const fit = (id) => { const [, , w, h] = D.places[id]; return Math.max(2, Math.min(h > 22 ? 3 : 4, Math.floor(114 / h), Math.floor(96 / w))); };
    const beast = ([id, hp, hearts, way, won], n) => el('li', { 'data-f': id, '--n': n }, el('div.pic', null, foe(id, fit(id))), el('h3.gm', null, T.foes[id]), el('p', null, life(hp), hearts ? harm(hearts) : null), el('p.way', null, T.k[way]),
      el('div.won', null, won.length ? ic('lock') : null, won.map(([, i]) => el('a', { href: '#chars/' + i, title: T.chars[i], 'aria-label': T.chars[i] }, who(i)))));
    return { stop: bosses.stop, open([want], again) {
      if (again || !herds[0].children.length) herds.forEach((h, k) => h.replaceChildren(...[D.beasts, D.dlc.beasts, D.tree.beasts][k].map(beast)));
      bosses.open([want], again);
      point($('#foes'), want);
    } };
  })();

  // ---------------------------------------------------------------- objets, reliques, Sceaux, trophees
  const goods = (() => {
    const box = $('#goods'), G = D.goods, MEDALS = ['bronze', 'silver', 'gold'];
    const cell = (id, icon, name, ...kids) => el('li', { 'data-f': id }, el('span.slot', null, it(icon)), el('div', null, el('h3.gm', null, name), ...kids));
    // bonus atteint a chaque niveau, et les fusions que l'objet permet
    function item([id, levels]) {
      const rows = {};
      levels.forEach((l, n) => l.forEach(([k, v]) => { rows[k] = (rows[k] || [0, 0, 0]).map((w, j) => (j < n ? w : w + v)); }));
      return el('article.win.sheet', { 'data-f': id }, el('header', null, el('span.slot', null, it(id)), el('h3.gm', null, T.i[id])), el('p.gm', null, T.id[id]),
        el('table', null, el('tr', null, el('td'), [1, 2, 3].map((n) => el('th', null, `${say('lv')} ${n}`))),
          Object.entries(rows).map(([k, r]) => el('tr.' + k, null, el('th', null, T.stats[k]), r.map((v) => el('td', null, v ? amount(k, v) : ''))))),
        el('div.mix', null, el('span', null, say('fuse')), D.fusions.filter((f) => f[2] === id).map(([f, w]) => el('a', { href: '#fusions/' + f }, it(w, T.w[w][0]), el('b', null, '='), it(f), el('span.gm', null, T.w[f][0])))));
    }
    const relic = ([id, tier, stats, rerolls, skips, price, stage]) => cell(id, id, T.r[id], el('p.tier' + tier, null, say('tier' + tier)),
      el('ul.stats', null, stats.map(stat), rerolls ? el('li.Luck', null, el('b', null, '+' + rerolls), say('reroll')) : null, skips ? el('li.Luck', null, el('b', null, '+' + skips), say('pass_')) : null),
      price ? el('p', null, it('rupee'), num(price)) : null, stage ? el('p', null, el('a', { href: '#foes/' + D.bosses.find((b) => b[1].some(([m, last]) => m === stage && last === 1))[0] }, T.maps[stage])) : null);
    const seal = ([id, score, rupees]) => cell(id, id, T.s[id][0], el('p.gm', null, T.s[id][1]), score ? el('p.up', null, el('span.nb', null, say('score_up', { n: score })), ' ', el('span.nb', null, say('rupee_up', { n: rupees }))) : null);
    function trophy([id, goals]) {
      const [a, b] = T.cups[id][1].split('{n}');
      const marks = goals.map((g, i) => (g ? el('span.nb', null, ic(MEDALS[i]), b === undefined ? null : id === 'time' ? `${g / 3600} h` : num(g)) : null));
      return cell(id, 't-' + id, T.cups[id][0], el('p.gm', null, a, ' ', marks, b));
    }
    const hoard = (title, about, cells) => el('div.win.hoard', null, title && el('h2', null, title), about && el('p.note.gm', null, about), el('ul', null, cells));
    const show = {
      items: () => el('div.things', null, G.items.map(item)),
      relics: () => [hoard(say('shop_r'), null, G.relics.filter((r) => r[5]).map(relic)), hoard(say('stage_r'), null, G.relics.filter((r) => r[6]).map(relic)), hoard(say('champ_r'), say('given'), G.relics.filter((r) => !r[5] && !r[6]).map(relic))],
      seals: () => hoard(null, null, G.seals.map(seal)),
      trophies: () => hoard(null, null, G.trophies.map(trophy)),
    };
    let shown = '';
    return { open([want]) {
      const kinds = Object.keys(show), kind = kinds.includes(want) ? want : kinds.find((k) => G[k].some((x) => x[0] === want)) || 'items';
      if (shown !== (shown = lang + kind)) {
        const names = { items: T.t.items_h, relics: say('relics'), seals: say('seals_t'), trophies: T.t.n_trophies_t };
        box.replaceChildren(el('nav.chips', null, kinds.map((k) => el('a', { href: '#items' + (k === 'items' ? '' : '/' + k), 'aria-current': k === kind && 'page' }, names[k]))), ...[show[kind]()].flat());
      }
      point(box, want);
    } };
  })();
  const plain = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  const chars = (() => {
    const grid = $('#hero-grid'), card = $('#hero-card'), find = $('#hero-find'), groups = $('#hero-groups'), none = $('#hero-none');
    let id = '', group = -1, cells = [], heads = [];
    function unlock(u) {
      if (!u) return null;
      const v = u[0] === 'Win' ? { s: T.maps[u[1]] } : u[0] === 'Slain' ? { s: T.foes[u[1]] } : { n: num(u[1] || 0) };
      return el('p.lock', null, ic(u[0] === 'Shop' || u[0] === 'Late' ? 'chest' : 'lock'), u[0] === 'Slain' ? el('a', { href: '#foes/' + u[1] }, say(u[0], v)) : el('span', null, say(u[0], v)));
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
      heads.forEach(({ at, h }, k) => { h.hidden = cells.slice(at, heads[k + 1] && heads[k + 1].at).every((c) => c.hidden); });
      none.hidden = n > 0; none.textContent = say('none');
      for (const b of $$('button', groups)) b.setAttribute('aria-pressed', +b.dataset.g === group);
    }
    find.addEventListener('input', sift);
    find.addEventListener('keydown', (e) => { if (e.key === 'Enter') { const c = cells.find((x) => !x.hidden); if (c) location.hash = c.hash; } });
    function open([want], again) {
      if (!cells.length) {
        cells = D.order.map((h) => el('a', { href: '#chars/' + h[0], 'data-c': h[0] }, who(h[0])));
        // un titre par serie, comme dans le jeu
        heads = cells.flatMap((c, i) => (i && D.order[i][6] === D.order[i - 1][6] && D.order[i][2] === D.order[i - 1][2] ? [] : [{ at: i, h: el('h3.gm', { 'data-s': D.order[i][6] }) }]));
        grid.replaceChildren(...heads.flatMap(({ at, h }, k) => [h, ...cells.slice(at, heads[k + 1] && heads[k + 1].at)]));
      }
      if (again || !groups.children.length) {
        heads.forEach(({ at, h }) => { h.textContent = T.series[h.dataset.s]; if (heads.filter((o) => D.order[o.at][2] === D.order[at][2]).length < 2) h.textContent = T.groups[D.order[at][2]]; });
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
    const clock = (t) => { t = Math.floor(t); const z = (n) => String(n).padStart(2, '0'), h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60; return (h ? h + ':' + z(m) : m) + ':' + z(t % 60); };
    // Boss Rush : pas de score, un temps (une heure moins les points, en centiemes)
    const rush = (s) => { const c = 360000 - s; return `${Math.floor(c / 6000)}:${String(Math.floor(c / 100) % 60).padStart(2, '0')}.${String(c % 100).padStart(2, '0')}`; };
    // Master Quest : des stages gagnes
    const points = (map, s) => (map === 'boss_rush' ? rush(s) : map === 'quest' ? [ic('castle'), ' ', num(s)] : num(s));
    const date = (day) => new Date(day * 864e5).toLocaleDateString(lang, { timeZone: 'UTC', year: 'numeric', month: 'long', day: 'numeric' });

    // pseudo dans la couleur de son titre ; titres 4 a 8 : cadre dore ; prestige : une Triforce qui se remplit
    function name(e) {
      const title = e.title & 15, p = Math.min(e.title >> 4, 4), n = el('b' + (title > 3 ? '.frame.f' + Math.min(title - 3, 5) : title ? '.t' + title : ''), null, e.name), o = el('span.nm', null, n);
      if (p > 0) {
        const tri = (x, y, on) => `<path d="M${x} ${y}l4 7h-8z" fill="${p > 3 ? '#b0101c' : on ? '#ffd23c' : '#5c5868'}"/>`, s = el('span.tri' + (p > 3 ? '.red' : p > 2 ? '.full' : ''));
        s.innerHTML = `<svg width="26" height="23" viewBox="0 0 17 15" role="img" aria-label="Prestige${p > 3 ? '' : ' ' + p}">${tri(8.5, 0, p > 2)}${tri(4, 8, true)}${tri(13, 8, p > 1)}</svg>`;
        o.append(s);
      }
      return o;
    }
    const first = (c) => String(c).split(',')[0];
    function podium(list, map) {
      if (!list.length) return null;
      return el('div.podium', null, list.slice(0, 3).map((e, i) => el('div.s' + (i + 1), null, who(first(e.character), true), el('div.box', null, ic(['gold', 'silver', 'bronze'][i]), name(e), el('div', null, points(map, e.score))))));
    }
    // detail du score, dans l'ordre du jeu (scores.rs, window_rows) : [nom, detail, points]
    function sum(e) {
      const p = e.parts, S = T.b.sum, plus = (n) => '+' + num(n), out = [];
      if (!p) return null;
      const exact = (s) => rush(360000 - Math.round(s * 100)), row = (k, about, pts) => out.push([S[k] || k, about, pts]);
      // ennemis d'avant le boss final, retrouves d'apres leurs points (profile.rs, counted_kills)
      const w = Math.round((e.seals || e.sealed || []).reduce((x, s) => x * (D.tough.seals[s] || 1), D.tough.diffs[e.difficulty] || 0) * 100), n = Math.ceil(p.kills * 5 / (w || 1));
      const before = p.flat && w && n < e.kills && Math.floor(n * w / 5) === p.kills;
      row(before ? 'before' : 'foes', num(before ? n : e.kills), plus(p.kills));
      if (before) row('all', num(e.kills), '');
      if (p.combo) row('combo', 'x' + (1 + p.combo / Math.max(p.kills, 1)).toFixed(2), plus(p.combo));
      row('time', p.won && p.down ? exact(p.down) : clock(e.time), plus(p.time));
      if (p.bosses) row('bosses', '', plus(p.bosses));
      if (p.mid) row('mid', exact(p.mid_fight), plus(p.mid));
      if (p.won) row('won', '', plus(p.won));
      if (p.fast || (p.won && p.fight)) {
        const from = 5 * Math.floor(Math.max(0, 100 - p.fast) / 8);
        row('fast', p.fight ? exact(p.fight) : `${from}-${from + 5} s`, `+${p.fast || 0} %`);
      }
      if (Math.abs(p.mult - 1) > .001) row('mult', '', 'x' + p.mult.toFixed(2));
      const gems = (p.rupees || 0) - (p.fusions || 0);
      if (gems > 0) row('rupees', num(gems / 10), plus(gems));
      if (p.fusions) row('fusions', num(Math.ceil(p.fusions / 5000)), plus(p.fusions));
      const guest = p.guest && D.bosses.find((b) => b[5] === p.guest);
      if (p.guest) row(guest ? T.foes[guest[0]] : say('mini'), '', plus(p.guest));
      if (p.clean) row('clean', '', plus(p.clean));
      row('score', '', num(e.score));
      return el('dl.sum', null, out.map(([k, about, pts]) => el('div', null, el('dt', null, k), ' ', el('dd', null, about), ' ', el('dd', null, pts))));
    }
    // les stages d'une quete, dans l'ordre ; le dernier, barre, est celui ou elle s'arrete
    const road = (e) => el('ol.road', null, [...e.stages, e.fell].filter(Boolean).map((m, k) => el('li' + (k < e.stages.length ? '' : '.fell'), { title: T.maps[m] }, thumb(m), el('span.sr', null, T.maps[m]))));
    function kit(e) {
      const b = e.build, group = (list, of) => (list && list.length ? el('div', null, list.map((x) => { const k = Array.isArray(x) ? x[0] : x; return of[k] ? it(k, Array.isArray(of[k]) ? of[k][0] : of[k]) : null; })) : null);
      return el('div.kit', null, b && [group(b.weapons, T.w), group(b.items, T.i), group(b.relics, T.r)], group(e.seals, T.s),
        el('span.hero-n', null, heroName(e.character)), el('span', null, [T.diffs[e.difficulty], clock(e.time), e.stages && `${say('lv')} ${num(e.level)}`].filter(Boolean).join(' - ')), sum(e), e.stages && road(e));
    }
    // tableau : 10 lignes, puis toutes ; « + » ouvre l'equipement
    function board(list, map, diff, top) {
      const more_t = say('gear') + ' - ' + T.b.sum.score;
      const body = el('tbody'), more = el('div.more-b');
      function rows(all) {
        body.replaceChildren(...list.slice(0, all ? list.length : 10).flatMap((e) => {
          const plus = el('button.plus', { type: 'button', 'aria-expanded': 'false', 'aria-label': more_t, title: more_t }, '+');
          const tr = el(`tr.${e.won ? 'won' : 'lost'}.r${e.rank}`, null,
            el('td', null, e.rank), el('td.mid', null, who(first(e.character))), el('td.wide', null, name(e)),
            diff && [el('td.hero-n.opt.mid', null, heroName(e.character)), el('td.opt.mid', null, el('small', null, e.stages ? clock(e.time) : T.diffs[e.difficulty] || ''))], el('td.num.opt.mid', null, el('small', null, num(e.kills)), ' ', ic('skull')),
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
    // stages a choisir, le record de chacun dans l'image
    const stages = (ids, root, top, cls = '') => el('div.stages' + cls, null, ids.map((m) => {
      const e = top(m);
      return el('a.win', { href: `${root}/${m}` }, el('div.pic', null, thumb(m), e && el('em', null, points(m, e.score))), el('div.cap', null, el('h3', null, T.maps[m]), el('div.top', null, e ? [ic('crown'), name(e)] : '-')));
    }));
    const hall = (h, icon, about, list, none) => el('div.win', null, el('h2', null, icon, h), about && el('p.note', null, about), medals(list, none));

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
        d.scores.length ? [podium(d.scores, d.map), el('div.win', null, board(d.scores.map((e) => ({ ...e, sealed: d.seals })), d.map, false))] : note(say('none_yet'))];
      },
      async world(map, players) {
        players = /^[1-4]$/.test(players) ? players : '1';
        const old = view === 'archive', root = '#scores/' + view, all = old ? D.maps : [...D.maps, ...D.dlc.maps, ...D.tree.maps], home = view === 'dlc' ? 'world' : view, file = old && await get('archive.json', true);
        if (!all.includes(map)) {
          const tops = old ? { stages: Object.fromEntries(D.maps.map((m) => [m, file.boards[m + '|1']])) } : await get('/api/tops?players=1', true);
          const top = (m) => (tops.stages[m] || [])[0];
          if (old) return stages(all.filter((m) => file.boards[m + '|1']), root, top);
          // les deux histoires, comme dans le jeu
          return [el('h2.title', null, 'A Link to the Past'), stages(D.maps, '#scores/world', top), el('h2.title', null, T.t.dlc_h), stages(D.dlc.maps, '#scores/world', top, '.dlc')];
        }
        const list = async (top) => (old ? file.boards[`${map}|${players}`] || [] : (await get(`/api/scores?map=${map}&players=${players}${top ? '&top=500' : ''}`, true)).scores);
        const rows = await list(), body = el('div.win');
        const fill = (l) => body.replaceChildren(...[board(l, map, true, old ? null : async () => fill(await list(true)))].flat());
        if (rows.length) fill(rows);
        return [el('div.win.banner', null, thumb(map), el('div', null, el('h3', null, T.maps[map]),
          el('div.chips', null, ['1', '2', '3', '4'].map((n) => el('a', { href: `${root}/${map}/${n}`, 'aria-current': n === players && 'true' }, n === '1' ? say('solo') : say('coop', { n }))))),
        el('a.btn', { href: '#scores/' + home }, '\u2190 ' + say({ world: 'story' }[home] || home))),
        rows.length ? [podium(rows, map), body] : note(say(old ? 'empty' : 'none_yet'))];
      },
      // adresse d'avant la 1.7.0 : les stages de The Minish Cap avaient leur onglet
      dlc: (map, players) => VIEWS.world(map, players),
      // Master Quest : les quetes, et le premier stage, qui a son classement
      async quest(map, players) {
        if (D.tree.maps.includes(map)) return VIEWS.world(map, players);
        const [q, tops] = await Promise.all([get('/api/quest?top=500', true), get('/api/tops?players=1', true)]), runs = q.runs.map((r) => ({ ...r, score: r.wins, won: true }));
        return [note(say('quest_about')), runs.length ? [podium(runs, 'quest'), el('div.win', null, board(runs, 'quest', true))] : note(say('quest_none')),
          el('h2.title', null, T.maps[D.tree.maps[0]]), note(say('tree_about')), stages(D.tree.maps, '#scores/quest', (m) => (tops.stages[m] || [])[0], '.one')];
      },
      async hall() {
        const [m, l] = await Promise.all([get('/api/daily/medals', true), get('/api/legends', true)]);
        return el('div.halls', null, hall(`${say('medals')} - ${say('daily')}`, ic('cup'), '', m.medals, 'medals_none'), hall(say('legends'), ic('crown'), say('legends_about'), l.solo, 'legends_none'),
          hall(say('knights'), it('mirror_shield'), say('knights_about'), l.coop, 'knights_none'));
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
      const mine = ++turn, chip = (v, icon, label) => el('a', { href: '#scores/' + v, 'aria-current': (view === 'dlc' ? 'world' : view) === v && 'true' }, icon ? ic(icon) : it('mojo'), label);
      const nav = el('div.chips', null, chip('daily', 'star', say('daily')), chip('world', 'globe', say('story')), chip('quest', '', say('quest')), chip('hall', 'cup', say('medals')), chip('history', 'scroll', say('history')));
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

  // ---------------------------------------------------------------- titre : de temps en temps, la fee du jeu passe et touche l'epee, qui brille comme sur
  // l'ecran titre d'A Link to the Past : une etoile s'ouvre sur la garde, puis un eclat descend la lame (memes durees que l'original).
  // Tout est dessine a points entiers sur la grille du titre (381 x 122) ; f compte des soixantiemes de seconde.
  if (!calm) {
    const logo = $('.logo'), AXIS = 236, load = (src) => new Promise((ok, no) => { const i = new Image(); i.onload = () => ok(i); i.onerror = no; i.src = src; });
    let cx, art, side = -1;
    const later = (s) => setTimeout(pass, s * 1000);
    const star = (x, y, f) => { // s'ouvre et se referme
      const k = f < 0 ? -1 : [4, 8, 14, 20, 26, 30, 34].findIndex((end) => f < end);
      if (k >= 0) cx.drawImage(art[1], [0, 1, 3, 4, 3, 1, 0][k] * 15, 0, 15, 15, x - 7, y - 7, 15, 15);
    };
    const glide = (a, b, u, wave) => [a[0] + (b[0] - a[0]) * u * u * (3 - 2 * u), a[1] + (b[1] - a[1]) * u + wave * Math.sin(u * 9.42) * Math.sin(u * Math.PI)].map(Math.round);
    async function pass() {
      // autre onglet, titre hors de vue ou encore en train d'arriver : plus tard
      if (document.hidden || !logo.offsetWidth || logo.getBoundingClientRect().bottom < 120 || logo.classList.contains('play')) return later(3);
      if (!art) {
        try { art = await Promise.all(['img/fairy.png?v=056b40a9', 'img/glint.png?v=d5cf1d5d', 'img/gleam.png?v=d6f7e962'].map(load)); } catch (e) { return; }
        const cv = el('canvas.fay', { width: 421, height: 142, 'aria-hidden': 'true' });
        logo.append(cv);
        cx = cv.getContext('2d');
        cx.translate(20, 10);
      }
      side = -side; // une fois de gauche a droite, une fois de droite a gauche
      const from = [side > 0 ? 8 : 372, 22], by = [AXIS - 15 * side, 9], to = [side > 0 ? 372 : 8, 14]; // au creux de la garde
      const near = 20 + Math.abs(by[0] - from[0]) / 1.1, off = near + 85, gone = off + Math.abs(to[0] - by[0]) / 1.4;
      const at = (f) => f < near ? glide(from, by, Math.max(0, (f - 20) / (near - 20)), -12) : f < off ? [by[0], by[1] + Math.round(2.5 * Math.sin((f - near) / 9))] : glide(by, to, Math.min(1, (f - off) / (gone - off)), 12);
      let t0 = 0;
      requestAnimationFrame(function draw(ms) {
        t0 = t0 || ms;
        const f = Math.floor((ms - t0) * .06);
        cx.clearRect(-20, -10, 421, 142);
        if (f > gone + 34 || !logo.offsetWidth) return later(18 + Math.random() * 14);
        requestAnimationFrame(draw);
        for (let b = 20; b < Math.min(f, gone); b += 5) { // poudre de fee : une petite croix, puis un point qui tombe et clignote
          const age = f - b, k = b / 5;
          if (age > 32) continue;
          const [x, y] = at(b), px = x - 5 * side + k * 7 % 9 - 4, py = y + k * 5 % 7 + (age >> 3);
          cx.fillStyle = ['#fff', '#fff0a8', '#a4acf0'][k % 3];
          if (age < 9) { cx.fillRect(px - 1, py, 3, 1); cx.fillRect(px, py - 1, 1, 3); } else if (age < 20 || age & 2) cx.fillRect(px, py, 1, 1);
        }
        const shine = f - near - 44;
        if (shine >= 0 && shine < 24) for (let c = 0; c < 11; c++) for (const [gold, h] of [[11, 14], [0, 10]]) { // en biais : or pale au bord, blanc au milieu
          const y = shine * 4 - 8 - (c * .7 | 0) + (14 - h) / 2;
          cx.drawImage(art[2], c + gold, y, 1, h, AXIS - 5 + c, 36 + y, 1, h);
        }
        star(AXIS, 27, f - near - 8);
        if (f >= 14 && f < gone) {
          cx.save();
          cx.translate(...at(f));
          cx.scale(-side, 1); // la baguette en avant
          cx.drawImage(art[0], f % 12 < 6 ? 0 : 16, 0, 16, 16, -8, -8, 16, 16);
          cx.restore();
        }
        star(...from, f);
        star(...to, f - Math.round(gone) + 14);
      });
    }
    later(5);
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
