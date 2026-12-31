// Catalogue des bruitages livrés : ambiances, du plus court au plus long.
use super::*;

pub(super) fn liste() -> Vec<Livre> {
    let famille = dit!("Ambiances");
    vec![
        livre!(famille, "vent", dit!("Vent"), 13.0, "Tvabutzku1234", Cc0, "https://commons.wikimedia.org/wiki/File:Howling_wind.ogg"),
        livre!(famille, "pluie", dit!("Pluie"), 14.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/RAIN/GENERAL/RAIN-Samsung%20Galaxy%20Smartphone%2C%20CU_Raining_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "pluie-forte", dit!("Forte pluie"), 14.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/RAIN/GENERAL/RAIN-Samsung%20Galaxy%20Smartphone%2C%20CU_Heavy_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "oiseaux", dit!("Chants d'oiseaux"), 14.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/AMBIENCES/BIRDSONG/AMBBird-Samsung%20Galaxy%20Smartphone%2C%20MCU_Birds%20Singing%2C%20Quiet%20Air%2C%20Distant%20Jets_The%20Designer%27s%20Choice_GNRL2.wav"),
        livre!(famille, "restaurant", dit!("Salle de restaurant"), 14.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/AMBIENCES/RESTAURANT%20%26%20BAR/AMBRest-Samsung%20Galaxy%20Smartphone%2C%20CU_Restaurant%20Or%20Bar%20Walla_The%20Designer%27s%20Choice_GNRL1.wav"),
        livre!(famille, "rue", dit!("Rue passante"), 14.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/AMBIENCES/TRAFFIC/AMBTraf-Samsung%20Galaxy%20Smartphone%2C%20CU_Traffic%2C%20Cars%2C%20Trucks%2C%20Buses%2C%20Motorcycle%2C%20Passing%2C%20Stop%20and%20Go_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "feu", dit!("Feu de camp"), 14.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FIRE/BURNING/FIREBurn-Samsung%20Galaxy%20Smartphone%2C%20CU_Campfire%20Crackling_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "nuit-ete", dit!("Nuit d'été"), 14.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/AMBIENCES/INSECT/AMBInsc-Samsung%20Galaxy%20Smartphone%2C%20CU_Night%20Noises%2C%20Crickets%2C%20Cicadas%2C%20Shakers_The%20Designer%27s%20Choice_GNRL1.wav"),
        livre!(famille, "foret", dit!("Forêt"), 14.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/AMBIENCES/RURAL/AMBRurl_Birds%2C%20Faint%20Room%20Tone%20Buzzing%2C%20Light%20Breeze%20Through%20Trees_The%20Designer%27s%20Choice_GNRL1.wav"),
        livre!(famille, "circulation-loin", dit!("Autoroute au loin"), 14.0, "stephan", DomainePublic, "https://commons.wikimedia.org/wiki/File:Highway_from_bridge_center.ogg"),
        livre!(famille, "metro", dit!("Métro qui démarre"), 14.0, "Chihayasassas", Cc0, "https://commons.wikimedia.org/wiki/File:Tokyo_Metropolitan_Government_Bureau_of_Transportation_5300_vvvf.ogg"),
        livre!(famille, "orage", dit!("Orage"), 16.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WEATHER/STORM/STORM-Samsung%20Galaxy%20Smartphone%2C%20CU_Thunder%20Rumbles%2C%20Crashes%2C%20Rain_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "mer", dit!("Vagues sur les galets"), 16.0, "earthcalling", DomainePublic, "https://commons.wikimedia.org/wiki/File:On_a_pebble_beach.ogg"),
    ]
}
