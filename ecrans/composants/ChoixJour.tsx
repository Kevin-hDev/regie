// Un mois sous son bouton, pour prendre un jour au lieu de l'écrire.
import { CalendarDays, ChevronLeft, ChevronRight } from 'lucide-react';
import { useEffect, useId, useRef, useState, type KeyboardEvent } from 'react';
import { ajouterMois, jourVoisin, joursAffiches, memeMois, midi, type Jour } from '../textes/jours.ts';
import { CHOISIR_JOUR, MOIS_APRES, MOIS_AVANT } from '../textes/saisieDate.ts';
import { cleJour, jourLong, jourSemaine, mois } from '../textes/temps.ts';
import { BoutonIcone } from './Bouton.tsx';
import { placer } from './flottant.ts';
import './choixJour.css';

const SEMAINE = 7;

export function ChoixJour({ jour, quand, fige }: { jour: Jour | null; quand: (jour: Jour) => void; fige?: boolean }) {
	const id = useId();
	const bouton = useRef<HTMLButtonElement>(null);
	const couche = useRef<HTMLDivElement>(null);
	const [vu, setVu] = useState<Jour>(() => cleJour(Date.now()));
	/** Les flèches emmènent le clavier avec elles ; les boutons du mois, non. */
	const aSuivre = useRef(false);
	const viser = () => couche.current?.querySelector<HTMLElement>('[tabindex="0"][data-jour]')?.focus();
	useEffect(() => {
		if (aSuivre.current) viser();
		aSuivre.current = false;
	}, [vu]);

	const avantBascule = ({ newState }: { newState: string }) => {
		if (newState !== 'open') return;
		setVu(jour ?? cleJour(Date.now()));
		requestAnimationFrame(() => { if (couche.current && bouton.current) placer(couche.current, bouton.current); });
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const suivant = jourVoisin(vu, evenement.key);
		if (suivant === undefined || !(evenement.target as HTMLElement).matches('[data-jour]')) return;
		evenement.preventDefault();
		aSuivre.current = true;
		setVu(suivant);
	};
	const choisir = (un: Jour) => { couche.current?.hidePopover(); bouton.current?.focus(); quand(un); };
	const jours = joursAffiches(vu, 'mois');
	const aujourdhui = cleJour(Date.now());
	return (
		<>
			<BoutonIcone ref={bouton} icone={CalendarDays} nom={CHOISIR_JOUR} disabled={fige} popoverTarget={id} />
			<div ref={couche} id={id} popover="auto" role="dialog" aria-label={CHOISIR_JOUR} className="choix-jour" onBeforeToggle={avantBascule} onToggle={({ newState }) => { if (newState === 'open') viser(); }} onKeyDown={surTouche}
				onBlur={({ relatedTarget, currentTarget }) => { if (relatedTarget && !currentTarget.contains(relatedTarget)) currentTarget.hidePopover(); }}>
				<header>
					<p aria-live="polite">{mois(midi(vu))}</p>
					<BoutonIcone icone={ChevronLeft} nom={MOIS_AVANT} onClick={() => setVu(ajouterMois(vu, -1))} />
					<BoutonIcone icone={ChevronRight} nom={MOIS_APRES} onClick={() => setVu(ajouterMois(vu, 1))} />
				</header>
				<div className="mois">
					{jours.slice(0, SEMAINE).map((un) => <span key={un} aria-hidden>{jourSemaine(midi(un)).charAt(0).toUpperCase()}</span>)}
					{jours.map((un) => (
						<button key={un} type="button" data-jour={un} tabIndex={un === vu ? 0 : -1} aria-label={jourLong(midi(un))} aria-current={un === aujourdhui ? 'date' : undefined} aria-pressed={un === jour} data-ailleurs={!memeMois(un, vu) || undefined} onClick={() => choisir(un)}>
							{Number(un.slice(8))}
						</button>
					))}
				</div>
			</div>
		</>
	);
}
