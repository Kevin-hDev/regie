// Catalogue des bruitages livrés : transitions, du plus court au plus long.
use super::*;

pub(super) fn liste() -> Vec<Livre> {
    let famille = dit!("Transitions");
    vec![
        livre!(famille, "baguette", dit!("Coup de baguette dans l'air"), 0.16, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH-Blue%20Snowball%20Microphone%2C%20CU_Stick%2C%20Small%2C%20Swishes%2C%20X4_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "sabre-grand", dit!("Choc d'épées"), 0.22, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WEAPONS/SWORD/WEAPSwrd-Samsung%20Galaxy%20Smartphone%2C%20CU_Sword%2C%20Hits_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tissu-2", dit!("Froissement rapide"), 0.36, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH-Samsung%20Galaxy%20Smartphone%2C%20MCU_Cloth%2C%20Swoosh_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "moyen", dit!("Balayage moyen"), 0.37, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH-Blue%20Snowball%20Microphone%2C%20MCU_Swishes%2C%20Medium%20Low_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tissu", dit!("Balayage de tissu"), 0.48, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH-Samsung%20Galaxy%20Smartphone%2C%20MCU_Cloth%2C%20Swoosh_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "griffe", dit!("Glissement sec"), 0.49, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH-Blue%20Snowball%20Microphone%2C%20CU_Swishes%2C%20Simulated%20Using%20Nails%20On%20Plastic%20Tray%2001_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "voix", dit!("Fiou à la bouche"), 0.49, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH_Vocal%2C%20Single_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "souffle-court", dit!("Souffle court"), 0.6, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DESIGNED/WHOOSH/DSGNWhsh-Blue%20Snowball%20Microphone%2C%20CU_Straw%2C%20Whoosh%20In_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "passage-eclair", dit!("Passage éclair"), 0.65, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/WHOOSH/WHSH-CU_Fly%20By%2C%20Short_The%20Designer%27s%20Choice_GNRL3.wav"),
        livre!(famille, "sabre", dit!("Lame qui siffle"), 0.65, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WEAPONS/SWORD/WEAPSwrd-Samsung%20Galaxy%20Smartphone_Sword%2C%20Hits%2C%20Scrapes%2C%20Shings_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "page", dit!("Page tournée"), 0.8, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/BOOK/OBJBook-Blue%20Snowball%20Microphone_Book%2C%20Page%2C%20Turn%2001_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "page-revue", dit!("Page de magazine"), 0.85, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/BOOK/OBJBook-Samsung%20Galaxy%20Smartphone%2C%20CU_Magazine%2C%20Page%20Flip_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "souffle", dit!("Souffle"), 0.89, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DESIGNED/WHOOSH/DSGNWhsh-Blue%20Snowball%20Microphone%2C%20CU_Straw%20Whooshes%2C%20Multiple%20Takes_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "souffle-paille-2", dit!("Souffle vif"), 1.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DESIGNED/WHOOSH/DSGNWhsh-Blue%20Snowball%20Microphone%2C%20CU_Straw%20Whooshes%2C%20Multiple%20Takes_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bas", dit!("Passage sourd"), 1.09, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH-Samsung%20Galaxy%20Smartphone%2C%20MCU_Low%20Pitched_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "rembobinage", dit!("Rembobinage"), 1.14, "Rafael Tavares Juliani", Cc0, "https://commons.wikimedia.org/wiki/File:Retrocedendo.ogg"),
        livre!(famille, "bas-2", dit!("Passage sourd long"), 1.16, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH-Samsung%20Galaxy%20Smartphone%2C%20MCU_Low%20Pitched_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "souffle-ample", dit!("Grand souffle venteux"), 1.86, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DESIGNED/WHOOSH/DSGNWhsh-CU_Swoosh%2C%20Huge%2C%20Windy_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "fleches", dit!("Flèche de dessin animé"), 1.99, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/IMPACT/TOONImpt-MCU_Comical%20Bow%20and%20Arrow%20Sequence%2C%20Different%20Twang_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "corde", dit!("Corde qui tournoie"), 2.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SWOOSHES/SWISH/SWSH-Samsung%20Galaxy%20Smartphone%2C%20CU_Rope%2C%20Twirling%20Swishes_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tournoiement", dit!("Tournoiement rapide"), 2.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/SWISH/TOONSwsh-Blue%20Snowball%20Microphone_Twirling%20Swishes%2C%20Fast_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "passage-eau", dit!("Passage liquide"), 2.13, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WATER/MOVEMENT/WATRMvmt-Samsung%20Galaxy%20Smartphone%2C%20CU_Whoosh%20By_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "futur", dit!("Passage de science-fiction"), 2.25, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/SCIFI/RETRO/SCIRetro_Synth%20Slide%20Up%2C%2050%27s%20Space_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "balayage-vent", dit!("Balayage de vent"), 2.46, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/SWISH/TOONSwsh-CU_Windy%20Swooshes%2001_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "supersonique", dit!("Bang supersonique"), 2.5, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/AIRCRAFT/MILITARY/AEROMil-CU_Jet%20Fighter%2C%20Sonic%20Boom_The%20Designer%27s%20Choice_GNRL1.wav"),
        livre!(famille, "souffle-grave", dit!("Souffle grave"), 2.96, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DESIGNED/WHOOSH/DSGNWhsh-CU_Slow%2C%20Low%20Whoosh_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "toupie-sifflet", dit!("Tourbillon sifflé"), 3.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/MISC/TOONMisc-CU_Spin%2C%20Slide%20Whistle%2C%20Windy%20Swooshes_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "balayage-vent-2", dit!("Balayage de vent long"), 3.33, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/SWISH/TOONSwsh-CU_Windy%20Swooshes%2002_Nicholas%20Judy_TDC.wav"),
    ]
}
