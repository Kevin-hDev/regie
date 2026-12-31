// Les réglages d'un son posé : une voix, une musique ou un bruitage.
import { Curseur } from '../../../composants/Curseur.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { BAISSE_DEPART_DB, BAISSE_MAX_DB, BAISSE_MIN_DB } from '../../../plateforme/contrat/bornes.ts';
import type { GesteMontage } from '../../../plateforme/contrat/GesteMontage.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import { fr } from '../../../textes/francais.ts';
import { db } from '../../../textes/musique.ts';
import * as T from '../../../textes/reglagesMontage.ts';
import { VitesseEtHauteur, VolumeEtFondus } from '../../video/musique/CurseursSon.tsx';
import type { Cible } from '../pistes/gestes.ts';
import type { LecteurMontage } from '../../../montage/useLecteurMontage.ts';
import { Enregistrer } from '../Enregistrer.tsx';
import { estEnregistree } from '../prises.ts';
import type { EtatMontage } from '../useMontage.ts';
import { reglerSon } from './regler.ts';
import type { Reglages } from './useReglages.ts';

type Props = { cible: Extract<Cible, { genre: 'son' }>; coupee: boolean; instant: () => number; fige: boolean; reglages: Reglages; montage: EtatMontage; lecteur: LecteurMontage };
export function ReglagesSon({ cible: { id, son, sorte, debutS, finS }, coupee, instant, fige, reglages, montage, lecteur }: Props) {
	const essayer = (geste: GesteMontage, changement: Partial<Partie>) => reglages.essayer(geste, reglerSon(id, sorte, changement));
	const poser = (geste: GesteMontage, changement: Partial<Partie>) => reglages.faire(geste, reglerSon(id, sorte, changement));
	// Absente ou nulle, selon qui l'a écrite.
	const baisse = son.baisse_db ?? null;
	return (
		<fieldset disabled={fige}>
			{coupee && <p className="discret">{fr(T.PISTE_COUPEE)}</p>}
			<VolumeEtFondus son={son} debutS={debutS} dureeS={finS - debutS} instant={instant} essayer={essayer} poser={poser} />
			{sorte === 'musique' && (
				<>
					<VitesseEtHauteur son={son} essayer={essayer} poser={poser} />
					<Interrupteur nom={T.BAISSER} valeur={baisse !== null} quand={(allume) => poser('baisser_sous_la_voix', { baisse_db: allume ? BAISSE_DEPART_DB : undefined })} />
					{baisse !== null && <Curseur nom={T.DE_COMBIEN} valeur={baisse} min={BAISSE_MIN_DB} max={BAISSE_MAX_DB} pas={1} texte={db(-baisse)} quand={(valeur) => essayer('baisser_sous_la_voix', { baisse_db: valeur })} />}
				</>
			)}
			{sorte === 'voix' && estEnregistree(son.morceau) && <Enregistrer key={id} montage={montage} lecteur={lecteur} aS={() => debutS} remplace={id} />}
		</fieldset>
	);
}
