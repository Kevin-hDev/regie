// Ce qui est dit, phrase par phrase. Tab s'y arrête une fois, les flèches vont de mot en mot ; la liste suit la vidéo tant qu'on la regarde.
import { ArrowDown, Pencil } from 'lucide-react';
import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState, useSyncExternalStore, type FocusEvent, type KeyboardEvent } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Copier } from '../../../composants/Copier.tsx';
import { useLignes } from '../../../composants/useLignes.ts';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Phrase } from '../../../plateforme/contrat/Phrase.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/paroles.ts';
import { CorrigerPhrase } from './CorrigerPhrase.tsx';
import { motA, phraseA } from './motDit.ts';
import { UnePhrase } from './UnePhrase.tsx';
import { useCorrection } from './useCorrection.ts';

/** Au-delà du dernier mot : le bouton pour corriger. */
const CORRIGER = Infinity;

/** Fenêtre étroite, c'est tout l'écran qui défile : suivre emmènerait la vidéo hors de la vue. */
const defileSeule = (liste: HTMLElement) => getComputedStyle(liste.closest('.volet')!).overflowY !== 'visible';

type Props = { video: Id; phrases: Phrase[]; lecteur: Lecteur; /** Faux : aucune vidéo où aller. */ lisible: boolean; /** Sans vidéo, l'instant demandé en arrivant. */ vise: number };

export function ListeParoles({ video, phrases, lecteur, lisible, vise }: Props) {
	const aide = useId();
	const zone = useRef<HTMLUListElement>(null);
	const correction = useCorrection(video);
	const { brouillon } = correction;
	const [arret, setArret] = useState<{ phrase: Id; place: number } | null>(null);
	/** Le clavier va à l'arrêt dès que sa ligne est là. */
	const aMener = useRef(false);
	const rangDe = (phrase: Id | undefined) => phrases.findIndex(({ id }) => id === phrase);
	const rangArret = rangDe(arret?.phrase);
	const { total, lignes, mesurer, enVue, voir } = useLignes(zone, phrases.length, rangArret < 0 ? null : rangArret, useCallback((rang: number) => phrases[rang].id, [phrases]));

	const instant = lisible ? lecteur.instant : () => vise;
	const rangDit = useSyncExternalStore(lecteur.suivre, () => phraseA(phrases, instant()));
	const dit = useSyncExternalStore(lecteur.suivre, () => motA(phrases, instant()));
	const suivie = useRef(0);
	/** Le clavier est venu dans la liste, sans la souris : rien ne bouge sous lui. Relu à l'arrivée seulement, car Espace après un clic rend `:focus-visible` vrai. */
	const auClavier = useRef(false);
	useEffect(() => {
		if (rangDit < 0) return;
		// Celle d'avant n'est plus à l'écran : la personne lit ailleurs, et la retrouvera en y revenant.
		const suivait = enVue(suivie.current, true);
		suivie.current = rangDit;
		if (suivait && !enVue(rangDit) && !auClavier.current && defileSeule(zone.current!)) voir(rangDit);
	}, [rangDit]);

	const mener = (phrase: Id | undefined, place: number) => { if (phrase !== undefined) { aMener.current = true; setArret({ phrase, place }); } };
	useLayoutEffect(() => {
		const boutons = (aMener.current && zone.current?.querySelectorAll<HTMLElement>(`li[data-index="${rangArret}"] :is(textarea, button)`)) || [];
		if (boutons.length === 0) return;
		aMener.current = false;
		boutons[Math.min(arret!.place, boutons.length - 1)].focus();
	});
	const surFocus = ({ target }: FocusEvent) => {
		auClavier.current = target.matches(':focus-visible');
		const ligne = target.closest('li')!;
		const place = ligne.querySelector('textarea') === null ? [...ligne.querySelectorAll('button')].indexOf(target as HTMLButtonElement) : CORRIGER;
		setArret({ phrase: phrases[Number(ligne.dataset.index)].id, place });
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const ligne = (evenement.target as Element).closest('li')!;
		if (evenement.metaKey || evenement.ctrlKey || evenement.altKey || evenement.shiftKey || ligne.querySelector('textarea') !== null) return;
		const rang = Number(ligne.dataset.index);
		const boutons = [...ligne.querySelectorAll('button')];
		const place = boutons.indexOf(evenement.target as HTMLButtonElement);
		const fin = place === boutons.length - 1;
		// D'une phrase à l'autre, un mot mène à un mot, et le bouton pour corriger au suivant.
		const enFace = (autre: number) => (fin ? CORRIGER : Math.min(place, (phrases[autre]?.mots.length ?? 1) - 1));
		const vers = { ArrowRight: fin ? [rang + 1, 0] : [rang, place + 1], ArrowLeft: place === 0 ? [rang - 1, CORRIGER] : [rang, place - 1], ArrowDown: [rang + 1, enFace(rang + 1)], ArrowUp: [rang - 1, enFace(rang - 1)], Home: [rang, 0], End: [rang, CORRIGER] }[evenement.key];
		if (vers === undefined) return;
		evenement.preventDefault();
		mener(phrases[vers[0]]?.id, vers[1]);
	};

	const rangCorrige = rangDe(brouillon?.phrase);
	// Reprise après « Annuler » : sa ligne a pu sortir de la page.
	useEffect(() => { if (correction.aSaisir.current && rangCorrige >= 0) voir(rangCorrige); }, [brouillon?.phrase]);
	const abandonner = () => { mener(brouillon?.phrase, CORRIGER); correction.abandonner(); };
	const enregistrer = async () => {
		const voisine = phrases[rangCorrige + 1] ?? phrases[rangCorrige - 1];
		const retiree = brouillon?.texte.trim() === '';
		if (await correction.enregistrer() && (document.activeElement === document.body || zone.current?.contains(document.activeElement))) mener(retiree ? voisine?.id : brouillon?.phrase, CORRIGER);
	};
	const arretee = rangArret < 0 ? { rang: lignes.find(({ rang }) => enVue(rang))?.rang ?? 0, place: 0 } : { rang: rangArret, place: arret!.place };

	return (
		<>
			{brouillon !== null && rangCorrige < 0 && (
				<div className="phrase-partie" role="group" aria-label={fr(T.CE_QUE_TU_AVAIS_ECRIT)}>
					<p>{fr(T.PHRASE_PARTIE)}</p>
					<p className="texte-libre">{brouillon.texte}</p>
					<div className="boutons"><Copier texte={brouillon.texte} quoi={T.CE_QUE_TU_AVAIS_ECRIT} /><Bouton onClick={correction.abandonner}>{T.JETER}</Bouton></div>
				</div>
			)}
			{phrases.length > 0 && (
				<>
					<p id={aide} className="lu-seulement">{fr(T.AIDE_LISTE)}</p>
					<ul ref={zone} className="paroles" tabIndex={-1} aria-label={T.LISTE} aria-describedby={aide} style={{ height: total }}>
						{lignes.map(({ rang, haut }) => phrases[rang] && (
							<li key={phrases[rang].id} ref={mesurer} data-index={rang} aria-setsize={phrases.length} aria-posinset={rang + 1} style={{ top: haut }} onFocus={surFocus} onBlur={() => { auClavier.current = false; }} onKeyDown={surTouche}>
								{rang === rangCorrige
									? <CorrigerPhrase phrase={phrases[rang]} correction={correction} enregistrer={() => void enregistrer()} abandonner={abandonner} />
									: <UnePhrase phrase={phrases[rang]} arret={rang === arretee.rang ? arretee.place : null} dit={dit} aller={lisible ? lecteur.aller : null} corriger={() => correction.ouvrir(phrases[rang])} />}
							</li>
						))}
					</ul>
				</>
			)}
			<div className="hors-de-vue">
				{rangCorrige >= 0 && !enVue(rangCorrige, true) && <Bouton icone={Pencil} onClick={() => { correction.aSaisir.current = true; voir(rangCorrige); }}>{T.VOIR_CORRECTION}</Bouton>}
				{lecteur.lecture && rangDit >= 0 && !enVue(rangDit, true) && <Bouton icone={ArrowDown} onClick={() => { zone.current!.focus({ preventScroll: true }); voir(rangDit); }}>{T.VOIR_DITE}</Bouton>}
			</div>
		</>
	);
}
