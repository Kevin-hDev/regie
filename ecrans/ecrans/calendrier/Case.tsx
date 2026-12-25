// Un jour du calendrier : son numéro, qui sert à y poser une vidéo, et ses sorties.
import { Plus } from 'lucide-react';
import { useId, useRef, useState, type ReactNode } from 'react';
import { placer } from '../../composants/flottant.ts';
import type { Sortie } from '../../donnees/sorties.ts';
import { autres, poserLe, toutesLe } from '../../textes/calendrier.ts';
import { fr } from '../../textes/francais.ts';
import { midi, type Jour } from '../../textes/jours.ts';
import { jourLong } from '../../textes/temps.ts';

/** Une ligne de plus que ça et la case déborde ; la dernière dit alors combien il en reste. */
const LIGNES = 5;

type Props = {
	jour: Jour; sorties: Sortie[]; /** La case montre tout, quelle que soit sa hauteur. */ entiere: boolean; ailleurs: boolean; aujourdhui: boolean; vise: boolean; choisi: boolean;
	carte: (sortie: Sortie) => ReactNode; poser: () => void;
};

export function Case({ jour, sorties, entiere, ailleurs, aujourdhui, vise, choisi, carte, poser }: Props) {
	const id = useId();
	const bouton = useRef<HTMLButtonElement>(null);
	const couche = useRef<HTMLDivElement>(null);
	const [ouverte, setOuverte] = useState(false);
	const montrees = entiere || sorties.length <= LIGNES ? sorties : sorties.slice(0, LIGNES - 1);
	const reste = sorties.length - montrees.length;
	const liste = (elements: Sortie[]) => <ul>{elements.map(carte)}</ul>;
	return (
		<section data-cible={jour} data-vide={sorties.length === 0 || undefined} data-ailleurs={ailleurs || undefined} data-vise={vise || undefined} aria-current={aujourdhui ? 'date' : undefined} aria-label={jourLong(midi(jour))}>
			<button type="button" className="numero" data-jour={jour} tabIndex={choisi ? 0 : -1} aria-label={fr(poserLe(jour, sorties.length))} onClick={poser}>
				<Plus className="icone petite" aria-hidden /><span className="long">{jourLong(midi(jour))}</span><b>{Number(jour.slice(8))}</b>
			</button>
			{montrees.length > 0 && liste(montrees)}
			{reste > 0 && (
				<>
					<button ref={bouton} type="button" className="reste" data-reste popoverTarget={id} aria-expanded={ouverte} tabIndex={choisi ? 0 : -1}>{autres(reste)}</button>
					<div ref={couche} id={id} popover="auto" role="dialog" aria-label={fr(toutesLe(jour))} className="tout-le-jour defile"
						onBeforeToggle={({ newState }) => {
							setOuverte(newState === 'open');
							if (newState === 'open') requestAnimationFrame(() => { if (couche.current && bouton.current) placer(couche.current, bouton.current); });
						}}
						onToggle={({ newState }) => { if (newState === 'open') couche.current?.querySelector('a')?.focus(); }}>
						<h2>{jourLong(midi(jour))}</h2>
						{ouverte && liste(sorties)}
					</div>
				</>
			)}
		</section>
	);
}
