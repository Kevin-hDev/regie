// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/controle.rs. Ne se modifie pas à la main.
import type { Sujet } from './Sujet.ts';

export const S_ECARTE: Record<Sujet['type'], boolean> = {
  "compte": false,
  "couverture": true,
  "credits": true,
  "duree": true,
  "fichier": false,
  "figes": true,
  "format": true,
  "lecon": true,
  "legende": true,
  "musique": true,
  "retours": true,
  "volume": true,
  "zones": true
};
