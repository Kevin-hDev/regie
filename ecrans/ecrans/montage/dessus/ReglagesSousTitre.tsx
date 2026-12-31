// Les réglages d'un sous-titre : sa phrase à lui, et le style de tous.
import { Curseur } from '../../../composants/Curseur.tsx';
import { Groupe } from '../../../composants/Groupe.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { SOUS_TITRE_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import type { PhraseVue } from '../../../montage/sousTitres.ts';
import type { StyleSousTitres } from '../../../plateforme/contrat/StyleSousTitres.ts';
import { MOTS } from '../../../textes/effetsTexte.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/montageDessus.ts';
import { pourCent } from '../../../textes/reglagesMontage.ts';
import type { Reglages } from '../reglages/useReglages.ts';
import type { EtatMontage } from '../useMontage.ts';
import { AllureDuTexte } from './AllureDuTexte.tsx';
import { MotDit } from './MotDit.tsx';
import { corriger, reglerSousTitres } from './reglerDessus.ts';
import { SaisieDuTexte } from './SaisieDuTexte.tsx';

/** `phrase` : le premier morceau de celle qu'on a choisie. */
export function ReglagesSousTitre({ phrase, montage, reglages }: { phrase: PhraseVue; montage: EtatMontage; reglages: Reglages }) {
	const { style, hauteur, mot_par_mot } = montage.vu.montage.sous_titres;
	const essayer = (change: Partial<StyleSousTitres>) => reglages.essayer('sous_titres', reglerSousTitres({ style: change }));
	const poser = (change: Partial<StyleSousTitres>) => reglages.faire('sous_titres', reglerSousTitres({ style: change }));
	return (
		<>
			<SaisieDuTexte key={`${phrase.media}/${phrase.id}`} montage={montage} nom={T.PHRASE_A_CORRIGER} valeur={phrase.mots.map((mot) => mot.texte).join(' ')} max={SOUS_TITRE_CARACTERES} geste="sous_titres" videPermis={false}
				calcul={(voulu) => corriger(phrase.media, phrase.id, 0, voulu)} />
			<p className="discret petit">{fr(T.VAUT_POUR_TOUS)}</p>
			<Curseur nom={T.HAUTEUR} valeur={hauteur} min={0} max={1} pas={0.01} texte={pourCent(hauteur)} quand={(voulue) => reglages.essayer('sous_titres', reglerSousTitres({ hauteur: voulue }))} />
			<Groupe nom={MOTS} memoire="montage-mots">
				{/* Les mots des montages d'avant paraissent d'un coup : le fondu ne vient qu'en rallumant ce réglage. */}
				<Interrupteur nom={T.MOT_PAR_MOT} valeur={mot_par_mot} quand={(voulu) => reglages.faire('sous_titres', reglerSousTitres({ mot_par_mot: voulu, ...(voulu && { style: { fondu_mots: true } }) }))} />
				<MotDit style={style} poser={poser} />
			</Groupe>
			<AllureDuTexte style={style} essayer={essayer} poser={poser} />
		</>
	);
}
