// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/export.rs. Ne se modifie pas à la main.
import type { Proportions } from './Proportions.ts';
import type { QualiteExport } from './QualiteExport.ts';
import type { TailleExport } from './TailleExport.ts';

/** Au-delà de tant d'images par seconde, c'est le second débit qui vaut. */
export const IMAGES_LENTES = 30;

/** [largeur, hauteur] */
export const CADRES: Record<TailleExport, Record<Proportions, [number, number]>> = {
  "1080p": {
    "16:9": [
      1920,
      1080
    ],
    "1:1": [
      1080,
      1080
    ],
    "4:5": [
      1080,
      1350
    ],
    "9:16": [
      1080,
      1920
    ]
  },
  "4k": {
    "16:9": [
      3840,
      2160
    ],
    "1:1": [
      2160,
      2160
    ],
    "4:5": [
      2160,
      2700
    ],
    "9:16": [
      2160,
      3840
    ]
  },
  "720p": {
    "16:9": [
      1280,
      720
    ],
    "1:1": [
      720,
      720
    ],
    "4:5": [
      720,
      900
    ],
    "9:16": [
      720,
      1280
    ]
  }
};

/** [jusqu'à IMAGES_LENTES, au-delà], en bits par seconde. */
export const DEBITS: Record<TailleExport, Record<QualiteExport, [number, number]>> = {
  "1080p": {
    "conseillee": [
      16000000,
      24000000
    ],
    "elevee": [
      24000000,
      36000000
    ],
    "legere": [
      8000000,
      12000000
    ]
  },
  "4k": {
    "conseillee": [
      48000000,
      72000000
    ],
    "elevee": [
      72000000,
      108000000
    ],
    "legere": [
      24000000,
      36000000
    ]
  },
  "720p": {
    "conseillee": [
      8000000,
      12000000
    ],
    "elevee": [
      12000000,
      18000000
    ],
    "legere": [
      4000000,
      6000000
    ]
  }
};
