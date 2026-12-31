// Catalogue des bruitages livrés : impacts, du plus court au plus long.
use super::*;

pub(super) fn liste() -> Vec<Livre> {
    let famille = dit!("Impacts");
    vec![
        livre!(famille, "claque", dit!("Claque"), 0.12, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FIGHT/IMPACT/FGHTImpt-Blue%20Snowball%20Microphone%2C%20CU_Smacks_The%20Designer%27s%20Choice_GNRL2.wav"),
        livre!(famille, "coup-sourd", dit!("Coup sourd"), 0.14, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/POP/TOONPop-Blue%20Snowball%20Microphone%2C%20CU_Thump%2C%20Several_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "claque-sifflee", dit!("Claque avec élan"), 0.18, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FIGHT/IMPACT/FGHTImpt-Blue%20Snowball%20Microphone%2C%20CU_Swish%2C%20Face%20Slap_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "boxe", dit!("Coup de gant de boxe"), 0.21, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FIGHT/IMPACT/FGHTImpt-Samsung%20Galaxy%20Smartphone%2C%20CU_Boxing%20Glove%20Hits_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bois-sourd", dit!("Coup sur une planche"), 0.23, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WOOD/IMPACT/WOODImpt-Samsung%20Galaxy%20Smartphone%2C%20CU_Board%20Hits_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "porte-metal", dit!("Porte de cage qui claque"), 0.4, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DOORS/METAL/DOORMetl-Samsung%20Galaxy%20Smartphone%2C%20CU_Cage%2C%20Reptile%2C%20Close_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "impact-metal", dit!("Impact métallique"), 0.47, "Shawn Eary", Cc0, "https://commons.wikimedia.org/wiki/File:Fake_Metal_Bat.wav"),
        livre!(famille, "bang", dit!("Grand bang"), 0.54, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/METAL/IMPACT/METLImpt-Samsung%20Galaxy%20Smartphone%2C%20CU_Bang_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "verre-brise", dit!("Verre qui casse"), 0.67, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/GLASS/BREAK/GLASBrk-CU_Shotglass%20Break_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "metal-mat", dit!("Choc métallique mat"), 0.71, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/METAL/IMPACT/METLImpt-Blue%20Snowball%20Microphone_Metal%2C%20Bong%2C%20Konk%2C%20Dull%2C%20Resonant_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "porte-machine", dit!("Hublot qui claque"), 0.73, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DOORS/APPLIANCE/DOORAppl-Samsung%20Galaxy%20Smartphone%2C%20CU_Washing%20Machine%20Door%2C%20Slam_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "orchestre", dit!("Coup d'orchestre"), 0.76, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MUSICAL/SAMPLE/MUSCSmpl_Orchestral%20Hits%2C%20Strings%2C%20Brass%2C%20Timp%20Hit%2C%20Many%20Takes_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bouteille-brisee", dit!("Bouteille brisée"), 0.8, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/GLASS/BREAK/GLASBrk_Coca%20Cola%20Bottle%20Smash_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "porte-bois", dit!("Porte en bois qui claque"), 0.89, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DOORS/WOOD/DOORWood-Samsung%20Galaxy%20Smartphone%2C%20CU_Close%2C%20Reverberant_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "grosse-caisse", dit!("Coup de grosse caisse"), 1.18, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MUSICAL/PERCUSSION/MUSCPerc-Samsung%20Galaxy%20Smartphone%2C%20CU_Bass%20Drum%2C%20Bang%2C%20Hit_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tuyau", dit!("Tuyau qui tombe"), 1.21, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/METAL/IMPACT/METLImpt-Samsung%20Galaxy%20Smartphone%2C%20CU_Pipe%2C%20Drop_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "explosion", dit!("Explosion"), 1.62, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/EXPLOSIONS/MISC/EXPLMisc-CU_Explosion_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bong-echo", dit!("Bong avec écho"), 1.91, "Shawn Eary", Cc0, "https://commons.wikimedia.org/wiki/File:Echo_Bong.wav"),
        livre!(famille, "tube-tonnerre", dit!("Boum de tube à tonnerre"), 2.02, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MUSICAL/PERCUSSION/MUSCPerc-Blue%20Snowball%20Microphone%2C%20CU_Thunder%20Tube%2C%20Boom%2C%20Rumble_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "impact-grave", dit!("Impact grave"), 2.95, "Unfa", Cc0, "https://commons.wikimedia.org/wiki/File:647712_unfa_braam.flac"),
        livre!(famille, "gong-doux", dit!("Gong feutré"), 4.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/BELLS/GONG/BELLGong-CU_Soft%20Crash_The%20Designer%27s%20Choice_GNRL1.wav"),
        livre!(famille, "deflagration", dit!("Explosion de dessin animé"), 4.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/IMPACT/TOONImpt_Explosion%2C%20Tremendous%2C%20Cartoon_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tonnerre", dit!("Coup de tonnerre"), 4.92, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WEATHER/THUNDER/THUN-Samsung%20Galaxy%20Smartphone%2C%20CU_Lightning%2C%20Big%2C%20Strike%2C%20Thunder%2C%20Boom%2C%20Rumble_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tonnerre-roulant", dit!("Tonnerre qui roule"), 4.99, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WEATHER/THUNDER/THUN-Samsung%20Galaxy%20Smartphone%2C%20CU_Thunder%2C%20Ripple%2C%20Boom_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "feu-artifice", dit!("Feu d'artifice"), 5.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FIREWORKS/COMMERCIAL/FRWKComr-Samsung%20Galaxy%20Smartphone%2C%20CU_Firework%2C%20Explosions%2C%20X4_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "gong", dit!("Gong"), 6.0, "stephan", Cc0, "https://commons.wikimedia.org/wiki/File:Gong55.ogg"),
    ]
}
