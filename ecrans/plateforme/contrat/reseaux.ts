// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/reseaux.rs. Ne se modifie pas à la main.
import type { CompteType } from './CompteType.ts';
import type { ReseauConnu } from './ReseauConnu.ts';

export const RESEAUX: ReseauConnu[] = [
  {
    "reseau": "tiktok",
    "codecs_image": [
      "h264",
      "hevc",
      "vp8",
      "vp9"
    ],
    "codecs_son": [],
    "zones": [
      {
        "x": 0.0,
        "y": 0.0,
        "largeur": 1.0,
        "hauteur": 0.125
      },
      {
        "x": 0.0,
        "y": 0.65625,
        "largeur": 1.0,
        "hauteur": 0.34375
      },
      {
        "x": 0.0,
        "y": 0.125,
        "largeur": 0.1111111111111111,
        "hauteur": 0.53125
      },
      {
        "x": 0.8888888888888888,
        "y": 0.125,
        "largeur": 0.1111111111111111,
        "hauteur": 0.53125
      },
      {
        "x": 0.8333333333333334,
        "y": 0.4375,
        "largeur": 0.05555555555555555,
        "hauteur": 0.21875
      }
    ],
    "source": "https://developers.tiktok.com/doc/content-posting-api-media-requirements",
    "lu_le": "2026-12-25",
    "reserve": "10 minutes au plus, mais certains comptes n'ont droit qu'à 3 ou 5. Zones d'après son gabarit pour les publicités : une publication ordinaire en cache moins."
  },
  {
    "reseau": "instagram",
    "codecs_image": [
      "h264",
      "hevc"
    ],
    "codecs_son": [
      "aac"
    ],
    "zones": [
      {
        "x": 0.0,
        "y": 0.0,
        "largeur": 1.0,
        "hauteur": 0.14010416666666667
      },
      {
        "x": 0.0,
        "y": 0.65,
        "largeur": 1.0,
        "hauteur": 0.35
      },
      {
        "x": 0.0,
        "y": 0.14010416666666667,
        "largeur": 0.06018518518518518,
        "hauteur": 0.5098958333333333
      },
      {
        "x": 0.9398148148148148,
        "y": 0.14010416666666667,
        "largeur": 0.06018518518518518,
        "hauteur": 0.5098958333333333
      }
    ],
    "source": "https://developers.facebook.com/docs/instagram-platform/instagram-graph-api/reference/ig-user/media",
    "lu_le": "2026-12-25",
    "reserve": "Zones d'après son guide pour les publicités : une publication ordinaire en cache moins."
  },
  {
    "reseau": "youtube",
    "codecs_image": [],
    "codecs_son": [],
    "zones": [
      {
        "x": 0.0,
        "y": 0.0,
        "largeur": 1.0,
        "hauteur": 0.15
      },
      {
        "x": 0.0,
        "y": 0.65,
        "largeur": 1.0,
        "hauteur": 0.35
      },
      {
        "x": 0.0,
        "y": 0.15,
        "largeur": 0.044444444444444446,
        "hauteur": 0.5
      },
      {
        "x": 0.8222222222222222,
        "y": 0.15,
        "largeur": 0.17777777777777778,
        "hauteur": 0.5
      }
    ],
    "source": "https://support.google.com/youtube/answer/15424877",
    "lu_le": "2026-12-25",
    "reserve": "YouTube accepte presque tous les formats, et conseille H.264 avec AAC. Au-delà de 3 minutes, une vidéo verticale n'est plus un Short. Au-delà de 15 minutes, il faut un compte validé par téléphone. Zones mesurées par des tiers : YouTube n'en publie pas."
  },
  {
    "reseau": "facebook",
    "codecs_image": [
      "h264",
      "hevc",
      "vp9",
      "av1"
    ],
    "codecs_son": [
      "aac"
    ],
    "zones": [],
    "source": "https://developers.facebook.com/docs/video-api/guides/reels-publishing",
    "lu_le": "2026-12-25",
    "reserve": "90 secondes pour un Reel envoyé par un autre outil. Depuis l'appli, Facebook a annoncé en 2025 ne plus avoir de limite : à vérifier."
  },
  {
    "reseau": "linkedin",
    "codecs_image": [],
    "codecs_son": [],
    "zones": [],
    "source": "https://www.linkedin.com/help/linkedin/answer/a548372",
    "lu_le": "2026-12-25",
    "reserve": "15 minutes d'après son aide, 30 d'après sa documentation pour développeurs."
  },
  {
    "reseau": "x",
    "codecs_image": [
      "h264"
    ],
    "codecs_son": [
      "aac"
    ],
    "zones": [],
    "source": "https://docs.x.com/x-api/media/quickstart/best-practices",
    "lu_le": "2026-12-25",
    "reserve": "2 minutes 20 sans abonnement : à vérifier. Avec un abonnement, la vidéo et le texte peuvent être bien plus longs."
  },
  {
    "reseau": "autre",
    "codecs_image": [],
    "codecs_son": [],
    "zones": [],
    "source": "",
    "lu_le": "",
    "reserve": ""
  }
];

export const COMPTES_TYPES: CompteType[] = [
  {
    "modele": "video_courte",
    "reseaux": {
      "tiktok": {
        "taille": {
          "largeur": 1080,
          "hauteur": 1920
        },
        "duree_min_s": null,
        "duree_max_s": 600.0,
        "legende_max": 2200
      },
      "instagram": {
        "taille": {
          "largeur": 1080,
          "hauteur": 1920
        },
        "duree_min_s": 3.0,
        "duree_max_s": 900.0,
        "legende_max": 2200
      },
      "youtube": {
        "taille": {
          "largeur": 1080,
          "hauteur": 1920
        },
        "duree_min_s": null,
        "duree_max_s": 180.0,
        "legende_max": 5000
      },
      "facebook": {
        "taille": {
          "largeur": 1080,
          "hauteur": 1920
        },
        "duree_min_s": 3.0,
        "duree_max_s": 90.0,
        "legende_max": null
      },
      "linkedin": {
        "taille": {
          "largeur": 1080,
          "hauteur": 1920
        },
        "duree_min_s": 3.0,
        "duree_max_s": 900.0,
        "legende_max": 3000
      },
      "x": {
        "taille": {
          "largeur": 1080,
          "hauteur": 1920
        },
        "duree_min_s": 0.5,
        "duree_max_s": 140.0,
        "legende_max": 280
      },
      "autre": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      }
    },
    "son": {
      "lufs": -14.0,
      "ecart": 1.0,
      "crete_max_db": -1.0
    },
    "fige_s": 1.5
  },
  {
    "modele": "video_longue",
    "reseaux": {
      "tiktok": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": null,
        "duree_max_s": 600.0,
        "legende_max": 2200
      },
      "instagram": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": 3.0,
        "duree_max_s": 900.0,
        "legende_max": 2200
      },
      "youtube": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": null,
        "duree_max_s": 43200.0,
        "legende_max": 5000
      },
      "facebook": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": 3.0,
        "duree_max_s": null,
        "legende_max": null
      },
      "linkedin": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": 3.0,
        "duree_max_s": 900.0,
        "legende_max": 3000
      },
      "x": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": 0.5,
        "duree_max_s": 140.0,
        "legende_max": 280
      },
      "autre": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      }
    },
    "son": {
      "lufs": -14.0,
      "ecart": 1.0,
      "crete_max_db": -1.0
    },
    "fige_s": 1.5
  },
  {
    "modele": "podcast",
    "reseaux": {
      "tiktok": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": null,
        "duree_max_s": 600.0,
        "legende_max": 2200
      },
      "instagram": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": 3.0,
        "duree_max_s": 900.0,
        "legende_max": 2200
      },
      "youtube": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": null,
        "duree_max_s": 43200.0,
        "legende_max": 5000
      },
      "facebook": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": 3.0,
        "duree_max_s": null,
        "legende_max": null
      },
      "linkedin": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": 3.0,
        "duree_max_s": 900.0,
        "legende_max": 3000
      },
      "x": {
        "taille": {
          "largeur": 1920,
          "hauteur": 1080
        },
        "duree_min_s": 0.5,
        "duree_max_s": 140.0,
        "legende_max": 280
      },
      "autre": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      }
    },
    "son": {
      "lufs": -14.0,
      "ecart": 1.0,
      "crete_max_db": -1.0
    },
    "fige_s": null
  },
  {
    "modele": "vide",
    "reseaux": {
      "tiktok": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      },
      "instagram": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      },
      "youtube": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      },
      "facebook": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      },
      "linkedin": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      },
      "x": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      },
      "autre": {
        "taille": null,
        "duree_min_s": null,
        "duree_max_s": null,
        "legende_max": null
      }
    },
    "son": {
      "lufs": -14.0,
      "ecart": 1.0,
      "crete_max_db": -1.0
    },
    "fige_s": 1.5
  }
];
