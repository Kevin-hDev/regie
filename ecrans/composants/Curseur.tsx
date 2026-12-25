import { useId } from 'react';
import { fr } from '../textes/francais.ts';
import './curseur.css';

type Props = { nom: string; valeur: number; min: number; max: number; pas: number; texte: string; quand: (valeur: number) => void; desactive?: boolean };

/** Un réglage continu avec sa valeur écrite, unité comprise. Flèches : un pas ; Maj ou Page : dix pas, comme le navigateur le fait. */
export function Curseur({ nom, valeur, min, max, pas, texte, quand, desactive }: Props) {
	const id = useId();
	const part = max > min ? ((valeur - min) / (max - min)) * 100 : 0;
	return (
		<div className="reglage">
			<label htmlFor={id}>{fr(nom)}</label>
			<input id={id} type="range" min={min} max={max} step={pas} value={valeur} disabled={desactive} aria-valuetext={fr(texte)} style={{ '--part': `${part}%` } as React.CSSProperties} onChange={({ target }) => quand(target.valueAsNumber)} />
			<output htmlFor={id}>{fr(texte)}</output>
		</div>
	);
}
