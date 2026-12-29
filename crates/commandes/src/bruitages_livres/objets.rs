// Catalogue des bruitages livrés : objets, du plus court au plus long.
use super::*;

pub(super) fn liste() -> Vec<Livre> {
    let famille = dit!("Objets");
    vec![
        livre!(famille, "stylo", dit!("Capuchon de feutre"), 0.13, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/WRITING/OBJWrite-Blue%20Snowball%20Microphone_Crayola%20Washable%20Dry%20Erase%20Marker%2C%20Close%20Top_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "interrupteur-mural", dit!("Interrupteur mural"), 0.21, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MECHANICAL/SWITCH/MECHSwtch-Samsung%20Galaxy%20Smartphone_Light%20Switch%2C%20Wall_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "photo", dit!("Appareil photo"), 0.36, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/COMMUNICATIONS/CAMERA/COMCam-Samsung%20Galaxy%20Smartphone%2C%20CU_Sitacon%20ST%203%2C%20Vintage%20Camera%2C%20Click_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "agrafeuse", dit!("Agrafeuse"), 0.37, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/OFFICE/OBJOffc-Blue%20Snowball%20Microphone%2C%20CU_Stapler%2C%20On%20Paper%2C%20No%20Staple_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "interrupteur", dit!("Interrupteur"), 0.42, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/MECHANICAL/SWITCH/MECHSwtch-Samsung%20Galaxy%20Smartphone%2C%20CU_Lamp%20Switch%20With%20Pull%20Chain_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "ruban", dit!("Ruban arraché"), 0.55, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/TAPE/OBJTape-Samsung%20Galaxy%20Smartphone%2C%20CU_Rip_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "ciseaux", dit!("Coup de ciseaux"), 0.72, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/OFFICE/OBJOffc-Samsung%20Galaxy%20Smartphone_Scissors%2C%20Cut%20on%20Paper%2C%20Single_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "piece", dit!("Pièce qui tombe"), 0.75, "ezwa", DomainePublic, "https://commons.wikimedia.org/wiki/File:Coin_dropped_on_wooden_floor.ogg"),
        livre!(famille, "fermeture", dit!("Fermeture éclair"), 0.75, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/ZIPPER/OBJZipr-Blue%20Snowball%20Microphone_Zipper%2C%20Jacket_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "papier-dechire", dit!("Papier déchiré"), 0.9, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/PAPER/RIP/PAPRRip-Blue%20Snowball%20Microphone%2C%20CU_Long_The%20Designer%27s%20Choice_GNRL2.wav"),
        livre!(famille, "canette", dit!("Canette qu'on ouvre"), 0.99, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/CONTAINER/OBJCont-Blue%20Snowball%20Microphone%2C%20CU_Soda%20Can%2C%20Open_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "allumette", dit!("Allumette craquée"), 1.12, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FIRE/IGNITE/FIREIgn-Samsung%20Galaxy%20Smartphone%2C%20CU_Match%20Strike_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "billets", dit!("Sac d'argent secoué"), 1.18, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/FOLEY/PROP/FOLYProp_Money%20Bag%2C%20Drop%2C%20Pick%20Up%2C%20Shaking_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "caisse-tiroir", dit!("Tiroir-caisse"), 1.2, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/TOYS/MECHANICAL/TOYMech-Blue%20Snowball%20Microphone%2C%20CU_Cash%20Register%2C%20Drawer%2C%20Open%2C%20Close%2C%20Bell_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "cles", dit!("Trousseau de clés"), 1.41, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/KEYS/OBJKey-Blue%20Snowball%20Microphone%2C%20CU_Keys%20Jingling_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "des", dit!("Lancer de dés"), 1.47, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/GAMES/MISC/GAMEMisc-Blue%20Snowball%20Microphone%2C%20CU_Dice%20Rolls%20On%20Wooden%20Surface_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "caisse", dit!("Caisse enregistreuse"), 1.54, "Wikimedia Commons", DomainePublic, "https://commons.wikimedia.org/wiki/File:Cash_register.ogg"),
        livre!(famille, "piece-tourne", dit!("Pièce qui tournoie"), 2.24, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/COIN/OBJCoin-Samsung%20Galaxy%20Smartphone%2C%20CU_Quarter%2C%20Drop%2C%20Spin%2002_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "toc-toc", dit!("Coups à la porte"), 2.49, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DOORS/KNOCK/DOORKnck-Samsung%20Galaxy%20Smartphone%2C%20CU_Master%20Bathroom%20Door%2C%20Knocks%2C%20Pounds_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "photo-instantane", dit!("Appareil instantané"), 2.5, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/COMMUNICATIONS/CAMERA/COMCam-Blue%20Snowball%20Microphone%2C%20CU_Polaroid%20Camera%2C%20Take%20Picture%2C%20Shoot%2C%20Dispense%20Picture_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "pieces", dit!("Poignée de pièces"), 2.94, "ezwa", DomainePublic, "https://commons.wikimedia.org/wiki/File:Shaking_coins_in_palm.ogg"),
        livre!(famille, "ecriture", dit!("Écriture au crayon"), 3.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/OBJECTS/WRITING/OBJWrite-Blue%20Snowball%20Microphone%2C%20MCU_Quill%2C%20Pen%2C%20Writing_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "grincement", dit!("Porte qui grince"), 3.99, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/DOORS/CREAK/DOORCreak-Samsung%20Galaxy%20Smartphone%2C%20CU_Two%2C%20Long_The%20Designer%27s%20Choice_GNRL1.wav"),
        livre!(famille, "eau", dit!("Eau versée dans un verre"), 4.0, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WATER/POUR/WATRPour_Water%20Pouring%2C%20Into%20Cup_Nicholas%20Judy_TDC.wav"),
    ]
}
