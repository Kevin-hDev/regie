// La feuille d'une erreur à ne plus refaire : la noter d'après un retour ou une image arrêtée, en ajouter une, ou la modifier.
import { useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Curseur } from '../../composants/Curseur.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { FIGE_DEPART_S, FIGE_MAX_S, FIGE_MIN_S, RETOUR_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Consigne } from '../../plateforme/contrat/Consigne.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { Verification } from '../../plateforme/contrat/Verification.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { RENONCER } from '../../textes/composants.ts';
import * as T from '../../textes/erreurs.ts';
import { fr } from '../../textes/francais.ts';
import { horloge } from '../../textes/temps.ts';
import './erreurs.css';

type Props = { /** L'erreur à modifier ; absent : une nouvelle. */ lecon?: Id; depart: Partial<Consigne>; fermer: () => void };

export function NePlusRefaire({ lecon, depart, fermer }: Props) {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const { donnees: demarrage } = useLecture({ type: 'demarrage' });
	const { donnees: videos } = useLecture({ type: 'videos' });
	const [phrase, setPhrase] = useState(depart.phrase ?? '');
	const [type, setType] = useState<Verification['type']>(depart.verification?.type ?? 'a_regarder');
	const [seuil, setSeuil] = useState(depart.verification?.type === 'fige' ? depart.verification.max_s : FIGE_DEPART_S);
	const [compte, setCompte] = useState<Id | null>(depart.compte ?? null);
	const [erreur, setErreur] = useState<string | null>(null);
	const parti = useRef(false);
	const comptes = demarrage?.atelier?.fiche.comptes ?? [];
	const { exemple = null, au_repos = false } = depart;
	const titre = videos?.find(({ id }) => id === exemple?.video)?.titre;
	const renoncer = () => { if (!parti.current) fermer(); };
	const noter = async () => {
		if (parti.current) return;
		if (phrase.trim() === '') return setErreur(T.PHRASE_VIDE);
		parti.current = true;
		try {
			const consigne: Consigne = { phrase: phrase.trim(), exemple, verification: type === 'fige' ? { type, max_s: seuil } : { type }, compte, au_repos };
			direAvecAnnuler(lecon === undefined ? T.NOTEE : T.CHANGEE, await agir({ type: 'ecrire_lecon', lecon: lecon ?? null, consigne }));
			fermer();
		} catch (cause) {
			setErreur(enErreur(cause).message);
		} finally {
			parti.current = false;
		}
	};
	const pourQui = compte === null ? T.TOUTES : (comptes.find(({ id }) => id === compte)?.nom ?? T.COMPTE_RETIRE);
	return (
		<Feuille titre={lecon === undefined ? T.NE_PLUS_REFAIRE : T.MODIFIER} quandFerme={renoncer}
			actions={<><Bouton onClick={renoncer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={enCours} onClick={() => void noter()}>{lecon === undefined ? T.NOTER : T.ENREGISTRER}</Bouton></>}>
			<div className="feuille-erreur">
				<Champ nom={T.PHRASE} valeur={phrase} quand={(ecrite) => { setPhrase(ecrite); setErreur(null); }} lignes={3} max={RETOUR_CARACTERES} exemple={T.PHRASE_EXEMPLE} erreur={erreur} fige={enCours} focus />
				{exemple && <p className="discret petit">{fr(titre === undefined ? T.exempleA(horloge(exemple.instant_s)) : T.exemple(titre, horloge(exemple.instant_s)))}</p>}
				<dl className="fiche-lue">
					<dt>{T.VERIFICATION}</dt>
					<dd><Menu nom={T.VERIFICATION} texte={T.VERIFICATIONS[type]} sections={[{ unSeul: true, entrees: (Object.keys(T.VERIFICATIONS) as Verification['type'][]).map((cle) => ({ cle, texte: T.VERIFICATIONS[cle], coche: cle === type, faire: () => setType(cle) })) }]} /></dd>
					<dt>{T.POUR_QUI}</dt>
					<dd><Menu nom={T.POUR_QUI} texte={pourQui} sections={[{ unSeul: true, entrees: [{ cle: '', texte: T.TOUTES, coche: compte === null, faire: () => setCompte(null) }, ...comptes.map(({ id, nom }) => ({ cle: id, texte: nom, coche: id === compte, faire: () => setCompte(id) }))] }]} /></dd>
				</dl>
				{type === 'fige' && <Curseur nom={T.SEUIL} valeur={seuil} min={FIGE_MIN_S} max={FIGE_MAX_S} pas={0.1} texte={T.seuil(seuil)} quand={setSeuil} />}
				<p className="discret petit">{fr(T.COMMENT[type])}</p>
			</div>
		</Feuille>
	);
}
