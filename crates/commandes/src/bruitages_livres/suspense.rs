// Catalogue des bruitages livrés : montées et suspense, du plus court au plus long.
use super::*;

pub(super) fn liste() -> Vec<Livre> {
    let famille = dit!("Montées et suspense");
    vec![
        livre!(famille, "cymbale-inversee", dit!("Aspiration inversée"), 0.96, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MUSICAL/PERCUSSION/MUSCPerc-Blue%20Snowball%20Microphone%2C%20CU_Desktop%20Drums%2C%20Cymbal%20Crashes_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "boum-inverse", dit!("Aspiration grave"), 2.02, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MUSICAL/PERCUSSION/MUSCPerc-Blue%20Snowball%20Microphone%2C%20CU_Thunder%20Tube%2C%20Boom%2C%20Rumble_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "gong-inverse", dit!("Gong à l'envers"), 2.19, "stephan", Cc0, "https://commons.wikimedia.org/wiki/File:Gong55.ogg"),
        livre!(famille, "inspiration", dit!("Grande inspiration"), 2.84, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/HUMAN/BREATH/HMNBrth-Blue%20Snowball%20Microphone_Breathing%2C%20Deep%2C%20Inhale%2C%20Exhale_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "montee", dit!("Montée"), 2.93, "Rafael Tavares Juliani", Cc0, "https://commons.wikimedia.org/wiki/File:Mini_Crescente_Finale.ogg"),
        livre!(famille, "sifflet-montant", dit!("Sifflet qui monte"), 3.01, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/WHISTLE/TOONWhis-Blue%20Snowball%20Microphone%2C%20CU_Slide%2C%20Long%2C%20Ascending_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "remontoir-sonnerie", dit!("Minuterie qui sonne"), 3.56, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CLOCKS/MECHANICS/CLOCKMech-Blue%20Snowball%20Microphone%2C%20CU_Cooking%20Timer%20Wind%20Up%2C%20Tick%2C%20Ring_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "roulement", dit!("Roulement de tambour"), 4.99, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MUSICAL/PERCUSSION/MUSCPerc-Blue%20Snowball%20Microphone%2C%20CU_Drum%2C%20Snare%2C%20Roll_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "cymbale-roulement", dit!("Roulement de cymbale"), 5.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MUSICAL/PERCUSSION/MUSCPerc-CU_Cymbal%2C%20Rolls%2C%20Stinger_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "battement-2", dit!("Cœur rapide"), 6.0, "ezwa", DomainePublic, "https://commons.wikimedia.org/wiki/File:Heartbeat_mitral_valve_150_bpm.ogg"),
        livre!(famille, "tic-tac", dit!("Tic-tac de minuteur"), 6.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CLOCKS/TICK/CLOCKTick-Blue%20Snowball%20Microphone%2C%20CU_Timer%2C%20Rapid_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tic-tac-pendule", dit!("Tic-tac d'horloge"), 6.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CLOCKS/TICK/CLOCKTick-Blue%20Snowball%20Microphone%2C%20MCU_Wall_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tic-tac-remontoir", dit!("Tic-tac mécanique"), 6.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CLOCKS/TICK/CLOCKTick-Blue%20Snowball%20Microphone%2C%20CU_Windup_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tic-tac-lent", dit!("Tic-tac lent"), 6.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CLOCKS/TICK/CLOCKTick-CU_Clocks%2C%20Ticking%2C%20Slowly_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "souffle-affole", dit!("Respiration affolée"), 6.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/HUMAN/BREATH/HMNBrth-Blue%20Snowball%20Microphone%2C%20CU_Hyperventillating%2C%20Crazed%20Man_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "battement", dit!("Battements de cœur"), 6.0, "Huckelberry A. Finne", DomainePublic, "https://commons.wikimedia.org/wiki/File:Infant_Heartbeat.ogg"),
        livre!(famille, "grondement", dit!("Grondement sourd"), 7.9, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MUSICAL/PERCUSSION/MUSCPerc-Blue%20Snowball%20Microphone%2C%20CU_Thunder%20Tube%2C%20Rumble_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "tonnerre-loin", dit!("Grondement d'orage"), 8.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WEATHER/THUNDER/THUN-Samsung%20Galaxy%20Smartphone%2C%20CU_Thunder%20Rumbles%2C%20From%20Interior%20of%20House%2C%20LFE_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "gong-montant", dit!("Gong chinois"), 9.98, "the_very_Real_Horst", Cc0, "https://commons.wikimedia.org/wiki/File:240382_the-very-real-horst_chinese-gong-finish-session-2014-06-10-29-143.wav"),
    ]
}
