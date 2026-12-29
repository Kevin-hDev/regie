// Les réglages d'un plan : son image d'un côté, son son de l'autre.
import { CaretsToAxisDashedVertical, Crop } from 'lucide-react';
import { useId } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Capsule } from '../../../composants/Capsule.tsx';
import { Curseur } from '../../../composants/Curseur.tsx';
import { Groupe } from '../../../composants/Groupe.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { bordDuFichier, coupeMax, couperBord, cranDuZoom, enDemiTours, zoomDuCran, type Bord } from '../../../montage/cadrer.ts';
import { DECALAGE_PLAN_MAX, ZOOM_PLAN_MAX, ZOOM_PLAN_MIN } from '../../../plateforme/contrat/bornes.ts';
import type { CadragePlan } from '../../../plateforme/contrat/CadragePlan.ts';
import type { GesteMontage } from '../../../plateforme/contrat/GesteMontage.ts';
import type { ModeCadrage } from '../../../plateforme/contrat/ModeCadrage.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { fr } from '../../../textes/francais.ts';
import { PHOTO_SANS_VITESSE, VITESSE_ONGLET } from '../../../textes/transitions.ts';
import * as T from '../../../textes/reglagesMontage.ts';
import { COUPER_SON } from '../../../textes/video.ts';
import { VolumeEtFondus } from '../../video/musique/CurseursSon.tsx';
import type { Cible } from '../pistes/gestes.ts';
import { MouvementCouleurs } from './MouvementCouleurs.tsx';
import { reglerCadrage, reglerPlan } from './regler.ts';
import { VitesseDuPlan } from './VitesseDuPlan.tsx';
import type { Reglages } from './useReglages.ts';

export type Onglet = 'image' | 'son' | 'vitesse';
type CiblePlan = Extract<Cible, { genre: 'plan' }>;
type Commun = { cible: CiblePlan; fige: boolean; reglages: Reglages };
export type Recadrage = { ouvert: boolean; basculer: () => void };

const CENTIEME = 0.01;
const MODES: ModeCadrage[] = ['remplir', 'tout_montrer'];
const BORDS: Bord[] = ['gauche', 'droite', 'haut', 'bas'];

type ImageProps = Commun & { /** Amène le trait de lecture sur le plan. */ voir: () => void; recadrage: Recadrage };
function ImageDuPlan({ cible: { id, plan: { cadrage } }, fige, reglages, voir, recadrage }: ImageProps) {
	const { mode, zoom, rotation, x, y, opacite, miroir, coupe } = cadrage;
	type Change = (cadrage: CadragePlan) => Partial<CadragePlan>;
	const essayer = (change: Change) => { voir(); reglages.essayer('cadrer', reglerCadrage(id, change)); };
	const poser = (change: Change) => { voir(); reglages.faire('cadrer', reglerCadrage(id, change)); };
	const part = (nom: string, champ: 'x' | 'y' | 'opacite', valeur: number, min: number, max: number) =>
		<Curseur nom={nom} valeur={valeur} min={min} max={max} pas={CENTIEME} texte={T.pourCent(valeur)} quand={(voulue) => essayer(() => ({ [champ]: voulue }))} />;
	return (
		<Groupe nom={T.CADRAGE} memoire="montage-cadrage">
			<fieldset disabled={fige}>
				{recadrage.ouvert ? BORDS.map((vu) => {
					const bord = bordDuFichier(vu, miroir);
					return <Curseur key={vu} nom={T.BORDS[vu]} valeur={coupe[bord]} min={0} max={coupeMax(coupe, bord)} pas={CENTIEME} texte={T.pourCent(coupe[bord])} quand={(valeur) => essayer((ici) => ({ coupe: couperBord(ici.coupe, bord, valeur) }))} />;
				}) : (
					<>
						<Capsule nom={T.CADRAGE} choix={MODES.map((un) => ({ valeur: un, texte: T.MODES[un] }))} valeur={mode} quand={(un) => poser(() => ({ mode: un }))} pleine />
						<Curseur nom={T.ZOOM} valeur={cranDuZoom(zoom)} min={cranDuZoom(ZOOM_PLAN_MIN)} max={cranDuZoom(ZOOM_PLAN_MAX)} pas={1} texte={T.pourCent(zoom)} quand={(cran) => essayer(() => ({ zoom: zoomDuCran(cran) }))} />
						<Curseur nom={T.ROTATION} valeur={enDemiTours(rotation)} min={-180} max={180} pas={1} texte={T.degres(enDemiTours(rotation))} quand={(valeur) => essayer(() => ({ rotation: valeur }))} />
						{part(T.EN_LARGEUR, 'x', x, -DECALAGE_PLAN_MAX, DECALAGE_PLAN_MAX)}
						{part(T.EN_HAUTEUR, 'y', y, -DECALAGE_PLAN_MAX, DECALAGE_PLAN_MAX)}
						{part(T.OPACITE, 'opacite', opacite, 0, 1)}
					</>
				)}
				<div className="boutons-ligne">
					<Bouton icone={Crop} aria-pressed={recadrage.ouvert} onClick={() => { voir(); recadrage.basculer(); }}>{T.RECADRER}</Bouton>
					<Bouton icone={CaretsToAxisDashedVertical} aria-pressed={miroir} onClick={() => poser((ici) => ({ miroir: !ici.miroir }))}>{T.RETOURNER}</Bouton>
				</div>
			</fieldset>
		</Groupe>
	);
}

type SonProps = Commun & { muets: boolean; instant: () => number };
function SonDuPlan({ cible: { id, plan, debutS, finS }, fige, reglages, muets, instant }: SonProps) {
	const essayer = (geste: GesteMontage, changement: Partial<Plan>) => reglages.essayer(geste, reglerPlan(id, () => changement));
	const poser = (geste: GesteMontage, changement: Partial<Plan>) => reglages.faire(geste, reglerPlan(id, () => changement));
	return (
		<fieldset disabled={fige}>
			{muets && <p className="discret">{fr(T.PISTE_COUPEE)}</p>}
			<Interrupteur nom={COUPER_SON} valeur={plan.muet} quand={(muet) => poser('silence', { muet })} />
			<VolumeEtFondus son={plan} debutS={debutS} dureeS={finS - debutS} instant={instant} essayer={essayer} poser={poser} />
			<Interrupteur nom={T.COMPTE_COMME_VOIX} valeur={plan.compte_comme_voix} quand={(compte) => poser('baisser_sous_la_voix', { compte_comme_voix: compte })} />
		</fieldset>
	);
}

type Props = ImageProps & SonProps & { sansSon: boolean; photo: boolean; onglet: Onglet; changerOnglet: (onglet: Onglet) => void };
export function ReglagesPlan({ sansSon, photo, onglet, changerOnglet, ...props }: Props) {
	const panneau = useId();
	const noms: Record<Onglet, string> = { image: T.IMAGE, son: T.SON, vitesse: VITESSE_ONGLET };
	return (
		<>
			<Capsule nom={T.QUOI_REGLER} choix={(['image', 'son', 'vitesse'] as const).map((un) => ({ valeur: un, texte: noms[un] }))} valeur={onglet} quand={changerOnglet} onglets={panneau} pleine />
			<div id={panneau} role="tabpanel" aria-label={noms[onglet]}>
				{onglet === 'image' ? <><ImageDuPlan {...props} /><MouvementCouleurs plan={props.cible.plan} fige={props.fige} reglages={props.reglages} voir={props.voir} /></>
					: onglet === 'vitesse' ? photo ? <p className="discret">{fr(PHOTO_SANS_VITESSE)}</p> : <VitesseDuPlan plan={props.cible.plan} fige={props.fige} reglages={props.reglages} />
					: sansSon ? <p className="discret">{fr(T.SANS_SON)}</p> : <SonDuPlan {...props} />}
			</div>
		</>
	);
}
