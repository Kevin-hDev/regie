// Catalogue des bruitages livrés : clics et notifications, du plus court au plus long.
use super::*;

pub(super) fn liste() -> Vec<Livre> {
    let famille = dit!("Clics et notifications");
    vec![
        livre!(famille, "bip", dit!("Bip"), 0.11, "IOII-IOIO-IIOI", Cc0, "https://commons.wikimedia.org/wiki/File:Kba-bleep1.wav"),
        livre!(famille, "touche-clavier", dit!("Touche de clavier"), 0.12, "Dustin_Davis", Cc0, "https://commons.wikimedia.org/wiki/File:399603_dustin-davis_typing.wav"),
        livre!(famille, "clic-bouton", dit!("Clic de bouton"), 0.15, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CLOCKS/MECHANICS/CLOCKMech-Samsung%20Galaxy%20Smartphone%2C%20CU_Plastic%20Alarm%2C%20Clock%20Button%2C%20Clicking_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bip-moniteur", dit!("Bip de moniteur"), 0.17, "samfk360", Cc0, "https://commons.wikimedia.org/wiki/File:Heart_Monitor_Beep--freesound.org.oga"),
        livre!(famille, "clic", dit!("Clic"), 0.19, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/COMPUTERS/KEYBOARD%20%26%20MOUSE/CMPTKey-Blue%20Snowball%20Microphone_Logitech%20M185%20Mouse%2C%20Clicking_Nicholas%20Judy_DC01.wav"),
        livre!(famille, "touche-entree", dit!("Touche Entrée"), 0.19, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/COMPUTERS/KEYBOARD%20%26%20MOUSE/CMPTKey-Blue%20Snowball%20Microphone%2C%20CU_Enter_Nicholas%20Judy_DC01.wav"),
        livre!(famille, "pop-aigu", dit!("Pop de bouchon"), 0.23, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/POP/TOONPop-Blue%20Snowball%20Microphone%2C%20CU_Test%20Tube%20Top_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bip-aigu", dit!("Bip aigu"), 0.25, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/BEEPS/GENERAL/BEEP-Blue%20Snowball%20Microphone_High%20Pitched_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "clic-interrupteur-appli", dit!("Clic sec"), 0.29, "stephan", DomainePublic, "https://commons.wikimedia.org/wiki/File:Clickick_switch.ogg"),
        livre!(famille, "pop", dit!("Pop"), 0.34, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/CARTOON/POP/TOONPop-Blue%20Snowball%20Microphone%2C%20CU_Detach_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bip-grave", dit!("Bip grave"), 0.34, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/BEEPS/GENERAL/BEEP-Blue%20Snowball%20Microphone_Low%20Pitched_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "touche-telephone", dit!("Touche de téléphone"), 0.4, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/COMMUNICATIONS/TELEPHONE/COMTelph-Blue%20Snowball%20Microphone%2C%20MCU_Telephone%2C%20Press%20Numbers%2C%20Single%2C%20Varied%20Tonal%20Beeps_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "ding-minuteur", dit!("Ding de minuteur"), 0.42, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/BELLS/HANDBELL/BELLHand-Blue%20Snowball%20Microphone%2C%20CU_Timer%20Ding_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "ding", dit!("Ding"), 0.45, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/BELLS/HANDBELL/BELLHand-Blue%20Snowball%20Microphone%2C%20CU_Ding_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "bulle", dit!("Bulle"), 0.46, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/WATER/BUBBLES/WATRBubl-Samsung%20Galaxy%20Smartphone_Bubble%2C%20Glugs%2C%20Multiple%2C%20Short%2001_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "erreur-retro", dit!("Erreur rétro"), 0.64, "Rafaeljuliani", Cc0, "https://commons.wikimedia.org/wiki/File:Erro_efeito_sonoro_retr%C3%B4.oga"),
        livre!(famille, "succes-retro", dit!("Succès rétro"), 0.65, "Rafaeljuliani", Cc0, "https://commons.wikimedia.org/wiki/File:Acerto_efeito_sonoro_retr%C3%B4.oga"),
        livre!(famille, "erreur-piano", dit!("Erreur au piano"), 0.77, "Rafael Tavares Juliani", Cc0, "https://commons.wikimedia.org/wiki/File:Som_de_Erro.ogg"),
        livre!(famille, "succes-court", dit!("Succès court"), 0.88, "Rafael Tavares Juliani", Cc0, "https://commons.wikimedia.org/wiki/File:Mini_Acerto_-_Aten%C3%A7%C3%A3o.ogg"),
        livre!(famille, "frappe-clavier", dit!("Frappe de clavier"), 1.04, "Dustin_Davis", Cc0, "https://commons.wikimedia.org/wiki/File:399603_dustin-davis_typing.wav"),
        livre!(famille, "tintement", dit!("Tintement posé"), 1.22, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/BELLS/MISC/BELLMisc-Blue%20Snowball%20Microphone%2C%20CU_Meditation%20Chime%2C%20Ring_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "sonnette-velo", dit!("Sonnette de vélo"), 1.31, "Soundscape_Leuphana", Cc0, "https://commons.wikimedia.org/wiki/File:Bicycle-bell-1.wav"),
        livre!(famille, "victoire", dit!("Victoire"), 1.51, "Thisik", Cc0, "https://commons.wikimedia.org/wiki/File:Win_sound_effect.wav"),
        livre!(famille, "sonnette-comptoir", dit!("Sonnette de comptoir"), 1.61, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/BELLS/HANDBELL/BELLHand-Samsung%20Galaxy%20Smartphone%2C%20CU_Desk%2C%20Ring%2001_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "vibration", dit!("Téléphone qui vibre"), 1.71, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/COMMUNICATIONS/CELLPHONE/COMCell-Blue%20Snowball%20Microphone_Samsung%20Galaxy%20Smartphone%2C%20Vibration_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "gagne", dit!("Carillon de gain"), 1.97, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/BELLS/HANDBELL/BELLHand-Samsung%20Galaxy%20Smartphone%2C%20CU_Desk%2C%20Winning%20Signal_Nicholas%20Judy_TDC.wav"),
        livre!(famille, "fin-de-partie", dit!("Fin de partie"), 2.36, "Rafaeljuliani", Cc0, "https://commons.wikimedia.org/wiki/File:Fim_efeito_sonoro_retr%C3%B4.oga"),
        livre!(famille, "sonnette-porte", dit!("Sonnette de porte"), 2.65, "Amada44", Cc0, "https://commons.wikimedia.org/wiki/File:Sound_Effect_-_Door_Bell.ogg"),
        livre!(famille, "carillon", dit!("Carillon électronique"), 2.74, "drb400atx", Cc0, "https://commons.wikimedia.org/wiki/File:Electronic_doorbell.ogg"),
        livre!(famille, "frappe-longue", dit!("Longue frappe au clavier"), 3.99, "Nicholas Judy", Cc0, "https://archive.org/details/designers-choice-complete/COMPUTERS/KEYBOARD%20%26%20MOUSE/CMPTKey-Blue%20Snowball%20Microphone%2C%20CU_Typing_Nicholas%20Judy_DC01.wav"),
    ]
}
