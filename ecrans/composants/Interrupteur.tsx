import { fr } from '../textes/francais.ts';
import './interrupteur.css';

export function Interrupteur({ nom, valeur, quand }: { nom: string; valeur: boolean; quand: (valeur: boolean) => void }) {
	return <button type="button" role="switch" aria-checked={valeur} className="interrupteur" onClick={() => quand(!valeur)}><span>{fr(nom)}</span><i aria-hidden /></button>;
}
