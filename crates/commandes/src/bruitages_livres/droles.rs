// Catalogue des bruitages livrés : drôles, du plus court au plus long.
use super::*;

pub(super) fn liste() -> Vec<Livre> {
    let famille = dit!("Drôles");
    vec![
        livre!(famille, "poulet", dit!("Poulet en caoutchouc"), 0.27, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/IMPACT/TOONImpt-Blue%20Snowball%20Microphone%2C%20CU_Rubber%20Chicken%20Squeaks%2C%20Punch_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bonk-cloche", dit!("Donk de cloche"), 0.31, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/IMPACT/TOONImpt-Blue%20Snowball%20Microphone%2C%20CU_Small%20Cowbell%20Donk_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bonk", dit!("Bonk sur la tête"), 0.43, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/IMPACT/TOONImpt_Hit%20on%20the%20Noggin_The%20Designer%27s%20Choice_FUNFX.wav"),
        livre!(famille, "sifflet-descend", dit!("Sifflet qui descend"), 0.46, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/WHISTLE/TOONWhis-Blue%20Snowball%20Microphone%2C%20CU_Slide%2C%20Down%2001_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "klaxon", dit!("Klaxon"), 0.47, "15HPanska_Ruttner_Jan", Cc0, "https://commons.wikimedia.org/wiki/File:Car_Horn.wav"),
        livre!(famille, "coucou", dit!("Coucou"), 0.5, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/WHISTLE/TOONWhis-CU_Whistle%2C%20Cuckoo%2C%20Comedic_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "gloups", dit!("Gloups"), 0.51, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/VOCAL/TOONVox-Blue%20Snowball%20Microphone%2C%20CU_Gulp%2C%20Comedic%2001_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "sifflet-monte-vite", dit!("Sifflet qui grimpe"), 0.52, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/WHISTLE/TOONWhis-Blue%20Snowball%20Microphone%2C%20CU_Slide%2C%20Up%2001_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "buzzer-rauque", dit!("Buzzer rauque"), 0.65, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/VOCAL/TOONVox-Blue%20Snowball%20Microphone%2C%20CU_Vocal%20Buzzer%2C%20Raspy_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "boing-ressort", dit!("Boing élastique"), 0.71, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/BOING/TOONBoing-Blue%20Snowball%20Microphone%2C%20CU_Large%2C%20Springy%20Bounces_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "disque-raye", dit!("Disque rayé"), 0.78, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/COMMUNICATIONS/PHONOGRAPH/COMPhono-Blue%20Snowball%20Microphone%2C%20CU_Record%2C%20Scratch_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "buzzer", dit!("Buzzer de mauvaise réponse"), 0.86, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/VOCAL/TOONVox-Blue%20Snowball%20Microphone%2C%20CU_Vocal%20Buzzer_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "ressort", dit!("Ressort"), 0.92, "Rafaeljuliani", Cc0, "https://commons.wikimedia.org/wiki/File:Slide_Pulo_Mola.ogg"),
        livre!(famille, "klaxon-poire", dit!("Klaxon à poire"), 1.11, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/HORN/TOONHorn-Blue%20Snowball%20Microphone%2C%20CU_Bicycle%2C%20Bulb%2C%20Honking_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "canard", dit!("Coin-coin"), 1.19, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/ANIMAL/TOONAnml-Blue%20Snowball%20Microphone%2C%20CU_Duck%20Whistle%2C%20Quacking_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "ba-dum-tss", dit!("Ba-dum-tss"), 1.33, "eggsandwichent", Cc0, "https://commons.wikimedia.org/wiki/File:Ba_dum_bum_stings.ogg"),
        livre!(famille, "rimshot", dit!("Ba-dum-tss à la batterie"), 1.38, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/TOYS/ELECTRONIC/TOYElec-Blue%20Snowball%20Microphone%2C%20MCU_Rimshot_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "glissando-piano", dit!("Glissando au piano"), 1.45, "Rafael Tavares Juliani", Cc0, "https://commons.wikimedia.org/wiki/File:Deslizando_o_dedo_no_piano.ogg"),
        livre!(famille, "canard-rieur", dit!("Canard qui rit"), 1.58, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/ANIMAL/TOONAnml-Samsung%20Galaxy%20Smartphone%2C%20CU_Duck%20Laughing_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "decollage", dit!("Départ en trombe"), 1.63, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/ZIP/TOONZip-CU_Anime%20Take%20Off%2C%20Comical_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "boing", dit!("Boing"), 1.84, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/BOING/TOONBoing-CU_Spring_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "boing-guitare", dit!("Boing descendant"), 2.49, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/BOING/TOONBoing-Samsung%20Galaxy%20Smartphone%2C%20CU_Guitar%2C%20Boing%2C%20Down_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "grillons", dit!("Grillons (silence gênant)"), 4.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/AMBIENCES/INSECT/AMBInsc-Samsung%20Galaxy%20Smartphone%2C%20CU_Crickets%2C%20Evening_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "rire", dit!("Éclats de rire"), 4.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/VOICES/LAUGH/VOXLaff-Blue%20Snowball%20Microphone%2C%20CU_Laughter_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "chute-explosion", dit!("Sifflement puis explosion"), 5.99, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/MISC/TOONMisc-CU_Falling%20Whistle%2C%20Explosion_Nicholas%20Judy_TDC.wav"),
    ]
}
