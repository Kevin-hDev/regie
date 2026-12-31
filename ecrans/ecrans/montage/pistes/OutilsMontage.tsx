// La barre au-dessus des pistes d'un montage : revenir en arrière, couper, enlever, dupliquer, supprimer, et le zoom à droite.
import { ArrowLeftToLine, ArrowRightToLine, Copy, History, Magnet, MoveHorizontal, Redo2, Scissors, Trash2, Undo2, ZoomIn, ZoomOut } from 'lucide-react';
import { useRef, useState, useSyncExternalStore, type CSSProperties } from 'react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { imageVue, instantDe } from '../../../montage/temps.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { fr } from '../../../textes/francais.ts';
import * as H from '../../../textes/historique.ts';
import { ENREGISTRE } from '../../../textes/montage.ts';
import * as M from '../../../textes/musique.ts';
import * as T from '../../../textes/pistesMontage.ts';
import { SUPPR, avecCommande, avecMaj } from '../../../textes/raccourcis.ts';
import { Historique } from '../../video/historique/Historique.tsx';
import { Outil } from '../../video/pistes/Outils.tsx';
import type { EtatMontage } from '../useMontage.ts';
import { cibleDe, couperGroupe, couperIci, enlever, enleverGroupe, type Raison } from './gestes.ts';
import type { Gestes } from './useGestesMontage.ts';
import type { Zoom } from './useZoom.ts';

/** Ce qui empêche de couper, d'enlever avant et d'enlever après, là où est le trait. En lecture il avance à chaque image : la barre ne se redessine que quand une réponse change. */
function useRaisons(montage: Montage, choisi: Id | null, choisis: ReadonlySet<Id>, lecteur: Lecteur): (Raison | null)[] {
	const garde = useRef<{ montage: Montage; choisis: ReadonlySet<Id>; image: number; dites: string } | null>(null);
	const { images_par_s: ips } = montage.format;
	const dites = useSyncExternalStore(lecteur.suivre, () => {
		const image = imageVue(lecteur.instant(), ips);
		const avant = garde.current;
		if (avant?.montage === montage && avant.choisis === choisis && avant.image === image) return avant.dites;
		const t = instantDe(image, ips);
		const reponses = choisis.size > 1
			? [couperGroupe(montage, choisis, t), enleverGroupe(montage, choisis, t, 'avant'), enleverGroupe(montage, choisis, t, 'apres')]
			: [couperIci(montage, choisi, t), enlever(montage, choisi, t, 'avant'), enlever(montage, choisi, t, 'apres')];
		garde.current = { montage, choisis, image, dites: reponses.map((reponse) => (typeof reponse === 'string' ? reponse : '')).join(' ') };
		return garde.current.dites;
	});
	return dites.split(' ').map((raison) => (raison === '' ? null : (raison as Raison)));
}

type Props = { montage: EtatMontage; lecteur: Lecteur; zoom: Zoom; gestes: Gestes };
export function OutilsMontage({ montage, lecteur, zoom, gestes }: Props) {
	const { vu: { montage: ecrit, lecture_seule }, choisi, choisis, aimant, enregistre } = montage;
	const { aller } = useAnnulation();
	const [historique, ouvrirHistorique] = useState(false);
	const [couper, avant, apres] = useRaisons(ecrit, choisi, choisis, lecteur);
	const pourquoi = (raison: Raison | null) => (lecture_seule ? T.RAISONS.lecture_seule : raison && T.RAISONS[raison]);
	const surUn = pourquoi(choisis.size < 2 && cibleDe(ecrit, choisi) === null ? 'choisir_dabord' : null);
	return (
		<div className="outils-pistes" role="toolbar" aria-label={M.OUTILS}>
			<Outil icone={Undo2} nom={H.ANNULER} touche={avecCommande('Z')} raison={null} faire={() => aller('annuler', ecrit.video)} />
			<Outil icone={Redo2} nom={H.RETABLIR} touche={avecCommande('Z', true)} raison={null} faire={() => aller('retablir', ecrit.video)} />
			<Outil icone={History} nom={H.HISTORIQUE} raison={null} faire={() => ouvrirHistorique(true)} />
			<i className="separe" aria-hidden />
			<Outil icone={Scissors} nom={M.COUPER} touche={avecCommande('B')} raison={pourquoi(couper)} faire={gestes.couper} />
			<Outil icone={ArrowLeftToLine} nom={T.ENLEVER_AVANT} touche="Q" raison={pourquoi(avant)} faire={gestes.enleverAvant} />
			<Outil icone={ArrowRightToLine} nom={T.ENLEVER_APRES} touche="W" raison={pourquoi(apres)} faire={gestes.enleverApres} />
			<Outil icone={Copy} nom={M.DUPLIQUER} touche={avecCommande('D')} raison={surUn} faire={() => gestes.dupliquer()} />
			<Outil icone={Trash2} nom={M.SUPPRIMER} touche={SUPPR} raison={surUn} faire={() => gestes.supprimer()} />
			<i className="separe" aria-hidden />
			<BoutonIcone icone={Magnet} nom={T.AIMANT} touche="P" aria-pressed={aimant} onClick={montage.basculerAimant} />
			{enregistre !== null && <span className="enregistre discret coupe" role="status">{fr(ENREGISTRE(enregistre))}</span>}
			<span className="loupe">
				<Outil icone={ZoomOut} nom={M.REDUIRE} touche={avecCommande('−')} raison={zoom.auPlusLoin ? M.DEJA_TOUT : null} faire={zoom.reduire} />
				<input type="range" min={0} max={100} step={1} value={Math.round(zoom.cran)} aria-label={T.ZOOM} style={{ '--part': `${zoom.cran}%` } as CSSProperties} onChange={({ target }) => zoom.poserCran(target.valueAsNumber)} />
				<Outil icone={ZoomIn} nom={M.AGRANDIR} touche={avecCommande('+')} raison={zoom.auPlusPres ? M.DEJA_GRAND : null} faire={zoom.agrandir} />
				<Outil icone={MoveHorizontal} nom={T.VOIR_TOUT} touche={avecMaj('Z')} raison={zoom.auPlusLoin ? M.DEJA_TOUT : null} faire={zoom.voirTout} />
			</span>
			{historique && <Historique video={ecrit.video} fermer={() => ouvrirHistorique(false)} />}
		</div>
	);
}
