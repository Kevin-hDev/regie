// Catalogue des bruitages livrés : gens, du plus court au plus long.
use super::*;

pub(super) fn liste() -> Vec<Livre> {
    let famille = dit!("Gens");
    vec![
        livre!(famille, "hoquet-surprise", dit!("Petits cris surpris"), 0.46, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/HUMAN/BREATH/HMNBrth-Blue%20Snowball%20Microphone%2C%20CU_Gasps%2C%20Short%2C%20Various_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "oh-surprise", dit!("Oh de surprise"), 1.38, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/HUMAN/BREATH/HMNBrth-Blue%20Snowball%20Microphone%2C%20CU_Gasp%2C%20Long_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "soupir", dit!("Soupir"), 1.79, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/HUMAN/BREATH/HMNBrth-Blue%20Snowball%20Microphone%2C%20CU_Sigh_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "oh-ah", dit!("Oh d'admiration"), 1.85, "starlite", DomainePublic, "https://commons.wikimedia.org/wiki/File:Ohhh_ahhh.ogg"),
        livre!(famille, "acclamations", dit!("Hourra"), 2.69, "starlite", DomainePublic, "https://commons.wikimedia.org/wiki/File:Hurray.ogg"),
        livre!(famille, "clap", dit!("Une personne applaudit"), 3.99, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/HUMAN/SKIN/HMNSkin-Blue%20Snowball%20Microphone%2C%20CU_Applause%2C%20Single%20Person%2C%20Clapping_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "pas-beton", dit!("Pas sur du béton"), 4.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FOOTSTEPS/HUMAN/FEETHmn-Samsung%20Galaxy%20Smartphone%2C%20MCU_Footsteps%20On%20Concrete_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "pas-feuilles", dit!("Pas dans les feuilles"), 4.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FOOTSTEPS/HUMAN/FEETHmn-Samsung%20Galaxy%20Smartphone%2C%20CU_Footsteps%2C%20Leaves_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "pas-escalier", dit!("Pas dans un escalier"), 4.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FOOTSTEPS/HUMAN/FEETHmn-Samsung%20Galaxy%20Smartphone_Walking%20Upstairs%2C%20Reverberant%20Hallway%2C%20Looped_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "foule-joie", dit!("Foule qui exulte"), 6.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CROWDS/APPLAUSE/CRWDApls-CU_Crowd%20Applause%2C%20Cheering%2C%20Yelling%2C%20Whooping_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "rires-salle", dit!("Rires de salle"), 6.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CROWDS/LAUGHTER/CRWDLaff-Samsung%20Galaxy%20Smartphone_Crowd%2C%20Laugh%20Track%2C%20Sitcom_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "applaudissements", dit!("Applaudissements"), 6.0, "thore", DomainePublic, "https://commons.wikimedia.org/wiki/File:Applause_ii.ogg"),
        livre!(famille, "applaudissements-longs", dit!("Applaudissements nourris"), 8.0, "Amada44", Cc0, "https://commons.wikimedia.org/wiki/File:Sound_Effects_-_Applause_after_a_concert.ogg"),
        livre!(famille, "bravos", dit!("Applaudissements qui montent"), 8.0, "stephan", DomainePublic, "https://commons.wikimedia.org/wiki/File:Slow_starting_applause.ogg"),
    ]
}
