import { fr } from '../textes/francais.ts';
import './progres.css';

/** L'avancement réel d'un travail, de 0 à 1. */
export const Progres = ({ nom, part }: { nom: string; part: number }) => <progress className="progres" max={1} value={part} aria-label={fr(nom)} />;
