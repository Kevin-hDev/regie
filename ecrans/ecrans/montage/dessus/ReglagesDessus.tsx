// Le volet quand un texte, une image par-dessus ou un sous-titre est choisi.
import { BringToFront, Captions, Image, SendToBack, Type } from 'lucide-react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Curseur } from '../../../composants/Curseur.tsx';
import { Groupe } from '../../../composants/Groupe.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { enDemiTours } from '../../../montage/cadrer.ts';
import { DECALAGE_PLAN_MAX, LARGEUR_DESSUS_MAX, LARGEUR_DESSUS_MIN } from '../../../plateforme/contrat/bornes.ts';
import type { Animation } from '../../../plateforme/contrat/Animation.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import { PLACE_ET_MOUVEMENT } from '../../../textes/effetsTexte.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/montageDessus.ts';
import { EN_HAUTEUR, EN_LARGEUR, OPACITE, ROTATION, degres, pourCent } from '../../../textes/reglagesMontage.ts';
import type { CibleDessus } from '../pistes/gestesDessus.ts';
import type { Reglages } from '../reglages/useReglages.ts';
import type { EtatMontage } from '../useMontage.ts';
import { passer, reglerDessus } from './reglerDessus.ts';
import { ReglagesSousTitre } from './ReglagesSousTitre.tsx';
import { ReglagesTexte } from './ReglagesTexte.tsx';

/** L'en-tête du volet : son icône, son nom et sa sorte. */
export function enteteDessus(cible: CibleDessus, media: string | undefined) {
	if (cible.genre === 'sous-titre') return [Captions, fr(T.SOUS_TITRE), T.ECRIT_VOIX] as const;
	const { contenu } = cible.dessus;
	return contenu.sorte === 'texte' ? ([Type, contenu.texte, T.TEXTE] as const) : ([Image, media, T.IMAGE_DESSUS] as const);
}

const ANIMATIONS: Animation[] = ['aucune', 'fondu', 'zoom', 'glisser', 'monter', 'descendre', 'flou', 'ouvrir', 'tourner'];
/** Une image n'a ni lettres ni mots. */
const DU_TEXTE: Animation[] = [...ANIMATIONS, 'lettres', 'mots'];

/** La place, l'arrivée, le départ et le rang : les mêmes pour un texte et une image. */
function PlaceDuDessus({ dessus, reglages }: { dessus: Dessus; reglages: Reglages }) {
	const { id, x, y, rotation, opacite, contenu } = dessus;
	const essayer = (change: Partial<Dessus>) => reglages.essayer('cadrer', reglerDessus(id, () => change));
	const curseur = (nom: string, valeur: number, champ: 'x' | 'y' | 'opacite', min: number, max: number) =>
		<Curseur nom={nom} valeur={valeur} min={min} max={max} pas={0.01} texte={pourCent(valeur)} quand={(voulue) => essayer({ [champ]: voulue })} />;
	const animation = (nom: string, champ: 'arrivee' | 'depart') => (
		<div className="ligne-menu">
			<span className="discret">{fr(nom)}</span>
			<Menu nom={nom} texte={T.ANIMATIONS[dessus[champ]]} sections={[{ unSeul: true, entrees: (contenu.sorte === 'texte' ? DU_TEXTE : ANIMATIONS).map((une) => ({ cle: une, texte: T.ANIMATIONS[une], coche: dessus[champ] === une, faire: () => reglages.faire('mouvement', reglerDessus(id, () => ({ [champ]: une }))) })) }]} />
		</div>
	);
	return (
		<Groupe nom={PLACE_ET_MOUVEMENT} memoire="montage-place">
			{contenu.sorte === 'media' && <Curseur nom={T.TAILLE} valeur={contenu.largeur} min={LARGEUR_DESSUS_MIN} max={LARGEUR_DESSUS_MAX} pas={0.01} texte={pourCent(contenu.largeur)} quand={(largeur) => essayer({ contenu: { ...contenu, largeur } })} />}
			<Curseur nom={ROTATION} valeur={enDemiTours(rotation)} min={-180} max={180} pas={1} texte={degres(enDemiTours(rotation))} quand={(valeur) => essayer({ rotation: valeur })} />
			{curseur(EN_LARGEUR, x, 'x', -DECALAGE_PLAN_MAX, DECALAGE_PLAN_MAX)}
			{curseur(EN_HAUTEUR, y, 'y', -DECALAGE_PLAN_MAX, DECALAGE_PLAN_MAX)}
			{curseur(OPACITE, opacite, 'opacite', 0, 1)}
			{animation(T.ARRIVEE, 'arrivee')}
			{animation(T.DEPART, 'depart')}
			<div className="boutons-ligne">
				<Bouton icone={BringToFront} onClick={() => reglages.faire('deplacer', passer(id, 1))}>{T.DEVANT}</Bouton>
				<Bouton icone={SendToBack} onClick={() => reglages.faire('deplacer', passer(id, -1))}>{T.DERRIERE}</Bouton>
			</div>
		</Groupe>
	);
}

export function ReglagesDessus({ cible, montage, reglages }: { cible: CibleDessus; montage: EtatMontage; reglages: Reglages }) {
	return (
		<fieldset disabled={montage.vu.lecture_seule}>
			{cible.genre === 'sous-titre' ? <ReglagesSousTitre phrase={cible.phrase} montage={montage} reglages={reglages} /> : (
				<>
					<ReglagesTexte dessus={cible.dessus} montage={montage} reglages={reglages} />
					<PlaceDuDessus dessus={cible.dessus} reglages={reglages} />
				</>
			)}
		</fieldset>
	);
}
