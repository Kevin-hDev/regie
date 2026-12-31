// Les pistes de sons, celles de Musique et celles d'un montage : un morceau se glisse dans le temps ou d'une piste à l'autre, ses bouts et ses coins se tirent.
import { Volume2, VolumeX } from 'lucide-react';
import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent, type PointerEvent, type ReactNode, type RefObject } from 'react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import { Piste as Rangee, balayer } from '../../../lecteur/Pistes.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { PISTES_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import * as T from '../../../textes/musique.ts';
import { Morceau } from './Morceau.tsx';
import { basculerLeSon, deplacer, etendueDe, modifier, nouvelId, trouver, type Cadre, type Calcul } from './montage.ts';
import { GESTES, tirer, type Prise, type Tirage } from './tirer.ts';
import { useGlisser } from './useGlisser.ts';

export const SEUIL_COLLE_PX = 8;
type Geste = (typeof GESTES)[Prise] | 'volume' | 'silence';
/** `pistes` : ce qu'on montre, geste compris ; `posees` : celles d'avant le geste. */
export type EtatSons<P extends Piste> = {
	pistes: P[]; posees: P[]; choisi: Id | null; choisir: (id: Id | null) => void;
	/** `glisse` : le geste continue. */ essayer: (geste: Geste, calcul: Calcul<P>, glisse?: boolean) => void;
	abandonner: () => void; lacher: () => void; faire: (geste: Geste, calcul: Calcul<P>) => void;
	titreDe: (morceau: Id) => string | null;
};
/** Ce que les pistes d'un montage ont en plus de celles de Musique. */
export type Vue<P extends Piste> = {
	/** Ce que la largeur du rail représente. */ porteeS: number; /** Ce qui défile. */ cadre: RefObject<HTMLElement | null>;
	/** D'autres instants où s'arrêter ; null : rien ne se colle. */ aimants: number[] | null; /** Rien ne s'y tire. */ fige: boolean;
	/** Ceux-là seulement sont des boutons ; les autres se voient sur `fond`. */ montres: ReadonlySet<Id>; /** Choisis à plusieurs : ils se tirent ensemble, par ce qui entoure les pistes. */ groupe: ReadonlySet<Id>; fond: (piste: P) => ReactNode;
	surVide: (evenement: { clientX: number; currentTarget: Element }, piste: P) => void;
	nomDe: (rang: number, combien: number) => string; sonDe: (rang: number, coupee: boolean) => string; classe: string; pistesMax: number;
};
type Tenu = { id: Id; prise: Prise; idPiste: Id };
type Props<P extends Piste> = { musique: EtatSons<P>; adresses?: ReadonlyMap<Id, string>; cadre: Cadre<P>; lecteur: Lecteur; /** Il est choisi : son réglage se montre. */ montrer: (id: Id) => void; vue?: Vue<P> };

export function PistesMusique<P extends Piste>({ musique, adresses, cadre, lecteur, montrer, vue }: Props<P>) {
	const { pistes, posees, choisi, essayer, abandonner } = musique;
	const { classe, nomDe, sonDe, pistesMax } = vue ?? { classe: 'musique', nomDe: T.piste, sonDe: T.sonDePiste, pistesMax: PISTES_MAX };
	const porteeS = vue?.porteeS ?? cadre.dureeS;
	const zone = useRef<HTMLDivElement>(null);
	const dernier = useRef<Tirage | null>(null);
	const aSuivre = useRef(false);
	/** Le nombre de pistes au début du geste : tant qu'il dure, aucune rangée ne bouge sous le doigt. */
	const [auDepart, setAuDepart] = useState<number | null>(null);

	const { tire, prendre: prendreUn, ecouteurs } = useGlisser<Tenu>(zone, {
		bouger: ({ id, prise, idPiste }, dx, y) => {
			const ici = trouver(posees, id);
			// Retiré ailleurs, il n'y a plus rien à tirer.
			if (ici === null) return false;
			setAuDepart((avant) => avant ?? posees.length);
			const parPixel = porteeS / Math.max(1, zone.current!.querySelector('.rail')!.clientWidth);
			dernier.current = { prise, idPiste, deltaS: dx * parPixel, versPiste: pisteSous(y) ?? dernier.current?.versPiste ?? ici.piste, lectureS: lecteur.instant(), seuilS: vue?.aimants === null ? 0 : SEUIL_COLLE_PX * parPixel, aimants: vue?.aimants ?? undefined };
			essayer(GESTES[prise], calculDe(id, dernier.current), true);
			return true;
		},
		oublier: () => { setAuDepart(null); abandonner(); },
		lacher: ({ id, prise }) => {
			if (dernier.current === null || trouver(posees, id) === null) return;
			aSuivre.current = true;
			// Refait sur les pistes posées en ce moment : ce qui a changé ailleurs pendant le geste reste.
			musique.faire(GESTES[prise], calculDe(id, dernier.current));
		},
	}, vue?.cadre);
	// Déplacé, un morceau peut changer de piste : le clavier le suit.
	useEffect(() => {
		if (!aSuivre.current) return;
		aSuivre.current = false;
		zone.current?.querySelector<HTMLElement>('[data-choisi] .morceau-corps')?.focus({ preventScroll: true });
	});

	const prendre = (id: Id) => (evenement: PointerEvent, prise: Prise) => {
		// Au doigt, un morceau pas encore choisi laisse défiler la page : on le touche d'abord, on le tire ensuite.
		if (evenement.pointerType === 'touch' && choisi !== id) return;
		dernier.current = null;
		prendreUn(evenement, { id, prise, idPiste: nouvelId() });
	};
	/** Comptée depuis celle du morceau : une annulation peut rendre une piste au-dessus avant que le geste parte. */
	const versLaPiste = (id: Id, piste: number) => {
		const sauts = piste - (trouver(posees, id)?.piste ?? 0);
		return (avant: P[]) => (trouver(avant, id)?.piste ?? 0) + sauts;
	};
	const calculDe = (id: Id, tirage: Tirage): Calcul<P> => {
		const versPiste = versLaPiste(id, tirage.versPiste);
		return (avant) => tirer(avant, id, { ...tirage, versPiste: versPiste(avant) }, cadre);
	};
	const pisteSous = (y: number): number | null => {
		const rang = [...(zone.current?.children ?? [])].findIndex((rangee) => { const { top, bottom } = rangee.getBoundingClientRect(); return y >= top && y <= bottom; });
		return rang === -1 ? null : rang;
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

	const enGlissant = auDepart !== null && tire?.prise === 'corps';
	return (
		<div ref={zone} className="pistes-musique" data-glisse={enGlissant || undefined} style={{ '--rangees': auDepart ?? pistes.length } as CSSProperties} {...ecouteurs}>
			{pistes.map((ligne, piste) => (
				<Rangee key={ligne.id} nom={nomDe(piste + 1, pistes.length)} className={auDepart !== null && piste >= auDepart ? `${classe} nouvelle` : classe} data-coupee={ligne.coupee || undefined} data-rangee={ligne.id}
					commande={<BoutonIcone icone={ligne.coupee ? VolumeX : Volume2} nom={sonDe(piste + 1, ligne.coupee)} aria-pressed={ligne.coupee} onClick={() => musique.faire('silence', (avant) => ({ pistes: basculerLeSon(avant, ligne.id), choisi }))} />}>
					{vue?.fond(ligne)}
					<div className="balayage" {...balayer(lecteur, porteeS)} onClick={(evenement) => (vue ? vue.surVide(evenement, ligne) : musique.choisir(null))} />
					{ligne.parties.filter(({ id }) => vue?.montres.has(id) ?? true).map((partie) => {
						const { debut, fin } = etendueDe(partie, cadre);
						const duGroupe = vue?.groupe.has(partie.id) ?? false;
						return (
							<Morceau key={partie.id} partie={partie} titre={musique.titreDe(partie.morceau)} debutS={debut} finS={fin} dureeS={porteeS} dureeMorceauS={cadre.dureeDe(partie.morceau)} adresse={adresses?.get(partie.morceau) ?? null}
								choisi={choisi === partie.id || duGroupe} choisir={() => montrer(partie.id)} prendre={vue?.fige || duGroupe ? undefined : prendre(partie.id)} surTouche={vue ? undefined : surTouche(piste, partie)} volume={vue ? undefined : gestesVolume(partie.id)} />
						);
					})}
				</Rangee>
			))}
			{enGlissant && pistes.length === auDepart && pistes.length < pistesMax && <Rangee nom="" className={`${classe} nouvelle`}><div className="depot">{T.NOUVELLE_PISTE}</div></Rangee>}
		</div>
	);
}
