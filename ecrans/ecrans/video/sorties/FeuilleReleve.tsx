// Noter les chiffres qu'un réseau montre pour une sortie, ou corriger un relevé.
import { useRef, useState } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { ChampDate } from '../../../composants/ChampDate.tsx';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import { MINUTE_MS } from '../../../donnees/useMaintenant.ts';
import { decimale, deuxPoints } from '../../../langue/ponctuation.ts';
import type { Chiffres } from '../../../plateforme/contrat/Chiffres.ts';
import type { Releve } from '../../../plateforme/contrat/Releve.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import type { VideoVue } from '../../../plateforme/contrat/VideoVue.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/chiffres.ts';
import { fr } from '../../../textes/francais.ts';
import { ecrireMoment, lireMoment, type Moment } from '../../../textes/saisieDate.ts';
import { FeuilleSortie } from '../../sorties/FeuilleSortie.tsx';

const MESURES = Object.keys(T.MESURES) as T.Mesure[];
type Props = { video: VideoVue; reseau: Reseau; nom: string; /** Absent : un nouveau relevé. */ releve: Releve | null; quandFerme: () => void };
type Faux = Partial<Moment> & { mesures?: Partial<Record<T.Mesure, string>>; aucun?: boolean };

export function FeuilleReleve({ video, reseau, nom, releve, quandFerme }: Props) {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const [ecrit, setEcrit] = useState<Moment>(() => ecrireMoment(releve?.le ?? new Date().toISOString()));
	const [saisies, setSaisies] = useState(() => Object.fromEntries(MESURES.map((mesure) => [mesure, decimale(releve?.chiffres[mesure])])) as Record<T.Mesure, string>);
	const [faux, setFaux] = useState<Faux>({});
	const parti = useRef(false);

	const envoi = async (faire: () => Promise<void>) => {
		if (parti.current) return;
		parti.current = true;
		try {
			await faire();
			quandFerme();
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		} finally {
			parti.current = false;
		}
	};
	const envoyer = () => {
		const lu = lireMoment(ecrit, 'passe');
		const lus = MESURES.map((mesure) => [mesure, T.lireChiffre(mesure, saisies[mesure])] as const);
		const mesures = Object.fromEntries(lus.filter(([, n]) => n === 'faux').map(([mesure]) => [mesure, mesure === 'partis_avant_3_s' ? T.POURCENTAGE_FAUX : T.CHIFFRE_FAUX]));
		const heure = 'le' in lu && Date.parse(lu.le) > Date.now() + MINUTE_MS ? { heure: T.FUTUR } : {};
		const erreurs: Faux = { ...('faux' in lu ? lu.faux : heure), ...(Object.keys(mesures).length > 0 && { mesures }), ...(lus.every(([, n]) => n === null) && { aucun: true }) };
		if ('faux' in lu || Object.keys(erreurs).length > 0) return setFaux(erreurs);
		const chiffres = Object.fromEntries(lus) as Chiffres;
		void envoi(async () => direAvecAnnuler(releve ? T.CORRIGES : T.NOTES, await agir({ type: 'noter_chiffres', video: video.id, reseau, releve: releve?.id ?? null, le: lu.le, chiffres })));
	};
	const retirer = () => void envoi(async () => direAvecAnnuler(T.RETIRE, await agir({ type: 'retirer_chiffres', video: video.id, reseau, releve: releve!.id })));

	return (
		<FeuilleSortie titre={fr(deuxPoints(releve ? T.CORRIGER_LE_RELEVE : T.NOTER_LES_CHIFFRES, nom))} video={video} bouton={releve ? T.ENREGISTRER : T.NOTER} enCours={enCours} envoyer={envoyer} quandFerme={quandFerme}
			geste={releve && <Bouton className="a-gauche" enCours={enCours} onClick={retirer}>{T.RETIRER_LE_RELEVE}</Bouton>}>
			<ChampDate nom={T.RELEVE_DU} sens="passe" valeur={ecrit} quand={(suite) => { setEcrit((avant) => ({ ...avant, ...suite })); setFaux({}); }} faux={faux} fige={enCours} />
			<p className="discret petit">{fr(T.LAISSE_VIDE)}</p>
			<div className="saisie-chiffres">
				{MESURES.map((mesure) => (
					<Champ key={mesure} nom={T.MESURES[mesure].nom} exemple={T.MESURES[mesure].unite} valeur={saisies[mesure]} quand={(suite) => { setSaisies((avant) => ({ ...avant, [mesure]: suite })); setFaux({}); }} max={20} erreur={faux.mesures?.[mesure] ?? null} fige={enCours} />
				))}
			</div>
			{faux.aucun && <p className="erreur" role="alert">{fr(T.AUCUN_CHIFFRE)}</p>}
		</FeuilleSortie>
	);
}
