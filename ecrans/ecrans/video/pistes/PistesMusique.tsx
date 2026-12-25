// Les pistes de musique : un morceau se glisse dans le temps ou d'une piste à l'autre, ses bouts et ses coins se tirent.
import { Volume2, VolumeX } from 'lucide-react';
import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent, type PointerEvent } from 'react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import { Piste, balayer } from '../../../lecteur/Pistes.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { PISTES_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import * as T from '../../../textes/musique.ts';
import type { MusiqueVideo } from '../musique/useMusique.ts';
import { Morceau } from './Morceau.tsx';
import { basculerLeSon, deplacer, etendueDe, modifier, nouvelId, trouver, type Cadre, type Calcul } from './montage.ts';
import { GESTES, tirer, type Prise, type Tirage } from './tirer.ts';

// Un doigt posé glisse toujours un peu : en deçà, c'est un appui.
const SEUIL_BOUGE_PX = { souris: 3, doigt: 10 };
const SEUIL_COLLE_PX = 8;
type Glissement = { pointeur: number; seuilPx: number; x: number; y: number; id: Id; prise: Prise; idPiste: Id; tirage: Tirage | null };
type Props = { musique: MusiqueVideo; adresses: ReadonlyMap<Id, string>; cadre: Cadre; lecteur: Lecteur; /** Il est choisi : son réglage se montre. */ montrer: (id: Id) => void };

export function PistesMusique({ musique, adresses, cadre, lecteur, montrer }: Props) {
	const { pistes, posees, choisi, essayer, abandonner } = musique;
	const zone = useRef<HTMLDivElement>(null);
	const geste = useRef<Glissement | null>(null);
	const aSuivre = useRef(false);
	/** Le nombre de pistes au début du geste : tant qu'il dure, aucune rangée ne bouge sous le doigt. */
	const [auDepart, setAuDepart] = useState<number | null>(null);

	const oublier = () => { geste.current = null; setAuDepart(null); abandonner(); };
	const oublierIci = useRef(oublier);
	oublierIci.current = oublier;
	useEffect(() => {
		if (auDepart === null) return;
		// Avant l'écran, pour qui Échap rend la liste.
		const surEchap = (evenement: globalThis.KeyboardEvent) => { if (evenement.key === 'Escape') { evenement.preventDefault(); evenement.stopPropagation(); oublierIci.current(); } };
		addEventListener('keydown', surEchap, true);
		return () => removeEventListener('keydown', surEchap, true);
	}, [auDepart]);
	// Déplacé, un morceau peut changer de piste : le clavier le suit.
	useEffect(() => {
		if (!aSuivre.current) return;
		aSuivre.current = false;
		zone.current?.querySelector<HTMLElement>('[data-choisi] .morceau-corps')?.focus({ preventScroll: true });
	});

	const prendre = (id: Id) => (evenement: PointerEvent, prise: Prise) => {
		// Au doigt, un morceau pas encore choisi laisse défiler la page : on le touche d'abord, on le tire ensuite.
		if (evenement.button !== 0 || (evenement.pointerType === 'touch' && choisi !== id)) return;
		geste.current = { pointeur: evenement.pointerId, seuilPx: SEUIL_BOUGE_PX[evenement.pointerType === 'mouse' ? 'souris' : 'doigt'], x: evenement.clientX, y: evenement.clientY, id, prise, idPiste: nouvelId(), tirage: null };
	};
	/** Comptée depuis celle du morceau : une annulation peut rendre une piste au-dessus avant que le geste parte. */
	const versLaPiste = (id: Id, piste: number) => {
		const sauts = piste - (trouver(posees, id)?.piste ?? 0);
		return (avant: Parameters<Calcul>[0]) => (trouver(avant, id)?.piste ?? 0) + sauts;
	};
	const calculDe = (id: Id, tirage: Tirage): Calcul => {
		const versPiste = versLaPiste(id, tirage.versPiste);
		return (avant) => tirer(avant, id, { ...tirage, versPiste: versPiste(avant) }, cadre);
	};
	const pisteSous = (y: number): number | null => {
		const rang = [...(zone.current?.children ?? [])].findIndex((rangee) => { const { top, bottom } = rangee.getBoundingClientRect(); return y >= top && y <= bottom; });
		return rang === -1 ? null : rang;
	};
	const bouger = (evenement: PointerEvent) => {
		const actuel = geste.current;
		if (actuel === null || evenement.pointerId !== actuel.pointeur || zone.current === null) return;
		const ici = trouver(posees, actuel.id);
		// Relâché hors de la fenêtre, personne ne l'a dit à la page ; retiré ailleurs, il n'y a plus rien à tirer.
		if (evenement.buttons === 0 || ici === null) return oublier();
		const dx = evenement.clientX - actuel.x;
		if (auDepart === null) {
			if (Math.hypot(dx, evenement.clientY - actuel.y) < actuel.seuilPx) return;
			zone.current.setPointerCapture(actuel.pointeur);
			setAuDepart(posees.length);
		}
		const parPixel = cadre.dureeS / Math.max(1, zone.current.querySelector('.rail')!.clientWidth);
		actuel.tirage = { prise: actuel.prise, idPiste: actuel.idPiste, deltaS: dx * parPixel, versPiste: pisteSous(evenement.clientY) ?? actuel.tirage?.versPiste ?? ici.piste, lectureS: lecteur.instant(), seuilS: SEUIL_COLLE_PX * parPixel };
		essayer(GESTES[actuel.prise], calculDe(actuel.id, actuel.tirage), true);
	};
	const lacher = () => {
		const actuel = geste.current;
		oublier();
		if (actuel === null || actuel.tirage === null || trouver(posees, actuel.id) === null) return;
		aSuivre.current = true;
		// Refait sur les pistes posées en ce moment : ce qui a changé ailleurs pendant le geste reste.
		musique.faire(GESTES[actuel.prise], calculDe(actuel.id, actuel.tirage));
	};
	const surTouche = (piste: number, partie: Partie) => (evenement: KeyboardEvent) => {
		if (evenement.metaKey || evenement.ctrlKey || evenement.altKey) return;
		const pas = evenement.shiftKey ? 1 : 0.1;
		const vers = { ArrowLeft: [-pas, 0], ArrowRight: [pas, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[evenement.key];
		if (vers === undefined) return;
		evenement.preventDefault();
		if (piste + vers[1] < 0) return;
		aSuivre.current = true;
		const versPiste = versLaPiste(partie.id, piste + vers[1]);
		essayer('deplacer', (avant) => deplacer(avant, partie.id, partie.debut_s + vers[0], versPiste(avant), cadre));
	};
	const gestesVolume = (id: Id) => ({ lacher: musique.lacher, abandonner, essayer: (volume: Partie['volume'], glisse: boolean) => essayer('volume', (avant) => modifier(avant, id, { volume }, cadre), glisse) });

	const enGlissant = auDepart !== null && geste.current?.prise === 'corps';
	return (
		<div ref={zone} className="pistes-musique" data-glisse={enGlissant || undefined} style={{ '--rangees': auDepart ?? pistes.length } as CSSProperties} onPointerMove={bouger} onPointerUp={lacher} onPointerCancel={oublier} onClick={({ target }) => { if ((target as Element).classList.contains('balayage')) musique.choisir(null); }}>
			{pistes.map(({ id: idPiste, coupee, parties }, piste) => (
				<Piste key={idPiste} nom={T.piste(piste + 1, pistes.length)} className={auDepart !== null && piste >= auDepart ? 'musique nouvelle' : 'musique'} data-coupee={coupee || undefined}
					commande={<BoutonIcone icone={coupee ? VolumeX : Volume2} nom={T.sonDePiste(piste + 1, coupee)} aria-pressed={coupee} onClick={() => musique.faire('silence', (avant) => ({ pistes: basculerLeSon(avant, idPiste), choisi }))} />}>
					<div className="balayage" {...balayer(lecteur)} />
					{parties.map((partie) => {
						const { debut, fin } = etendueDe(partie, cadre);
						return (
							<Morceau key={partie.id} partie={partie} titre={musique.morceaux.get(partie.morceau)?.titre ?? null} debutS={debut} finS={fin} dureeS={cadre.dureeS} dureeMorceauS={cadre.dureeDe(partie.morceau)} adresse={adresses.get(partie.morceau) ?? null}
								choisi={choisi === partie.id} choisir={() => montrer(partie.id)} prendre={prendre(partie.id)} surTouche={surTouche(piste, partie)} volume={gestesVolume(partie.id)} />
						);
					})}
				</Piste>
			))}
			{enGlissant && pistes.length === auDepart && pistes.length < PISTES_MAX && <Piste nom="" className="musique nouvelle"><div className="depot">{T.NOUVELLE_PISTE}</div></Piste>}
		</div>
	);
}
