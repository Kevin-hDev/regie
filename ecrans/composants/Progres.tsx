import type { CSSProperties } from 'react';
import { fr } from '../textes/francais.ts';
import './progres.css';

/** L'avancement réel d'un travail, de 0 à 1. */
export const Progres = ({ nom, part }: { nom: string; part: number }) => <progress className="progres" max={1} value={part} aria-label={fr(nom)} />;

/** Le même, à la place d'une icône. null : il attend. La part s'écrit à côté. */
export const Rondeau = ({ part }: { part: number | null }) => <i className="rondeau" style={{ '--part': part ?? 0 } as CSSProperties} aria-hidden />;
