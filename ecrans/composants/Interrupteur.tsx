import type { ReactNode } from 'react';
import { fr } from '../textes/francais.ts';
import './interrupteur.css';

/** avant : un logo, devant le nom. */
export function Interrupteur({ nom, avant, valeur, quand }: { nom: string; avant?: ReactNode; valeur: boolean; quand: (valeur: boolean) => void }) {
	return <button type="button" role="switch" aria-checked={valeur} className="interrupteur" onClick={() => quand(!valeur)}><span>{avant}{fr(nom)}</span><i aria-hidden /></button>;
}
