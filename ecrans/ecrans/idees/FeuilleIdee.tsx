// La feuille d'une idée ou d'une accroche : la noter, ou la modifier.
import { useRef, useState, type KeyboardEvent } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Capsule } from '../../composants/Capsule.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { LIEN } from '../../donnees/lien.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { IDEE_NOTES_CARACTERES, LIEN_CARACTERES, NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { GenreIdee } from '../../plateforme/contrat/GenreIdee.ts';
import type { Idee } from '../../plateforme/contrat/Idee.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { RENONCER } from '../../textes/composants.ts';
import * as T from '../../textes/idees.ts';
import { LIEN_EXEMPLE, LIEN_FAUX } from '../../textes/sorties.ts';
import { lireEtiquettes } from './etiquettes.ts';
import './idees.css';

export function FeuilleIdee({ idee, genre: depart, quandFerme }: { /** Celle qu'on modifie ; absente : une nouvelle. */ idee?: Idee; genre: GenreIdee; quandFerme: () => void }) {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const [genre, setGenre] = useState(idee?.note.genre ?? depart);
	const [phrase, setPhrase] = useState(idee?.note.phrase ?? '');
	const [notes, setNotes] = useState(idee?.note.notes ?? '');
	const [etiquettes, setEtiquettes] = useState(idee?.note.etiquettes.join(', ') ?? '');
	const [lien, setLien] = useState(idee?.note.lien ?? '');
	const [erreur, setErreur] = useState<{ phrase?: string; lien?: string }>({});
	const parti = useRef(false);
	const renoncer = () => { if (!parti.current) quandFerme(); };
	const noter = async () => {
		if (parti.current) return;
		const adresse = lien.trim();
		const faux = { phrase: phrase.trim() === '' ? T.PHRASE_VIDE : undefined, lien: adresse !== '' && !LIEN.test(adresse) ? LIEN_FAUX : undefined };
		if (faux.phrase || faux.lien) return setErreur(faux);
		parti.current = true;
		try {
			const note = { genre, phrase: phrase.trim(), notes: notes.trim(), etiquettes: lireEtiquettes(etiquettes), lien: adresse };
			direAvecAnnuler(idee === undefined ? T.NOTEE[genre] : T.CHANGEE[genre], await agir({ type: 'ecrire_idee', idee: idee?.id ?? null, note }));
			quandFerme();
		} catch (cause) {
			setErreur({ phrase: enErreur(cause).message });
		} finally {
			parti.current = false;
		}
	};
	const entree = (evenement: KeyboardEvent) => { if (evenement.key === 'Enter') { evenement.preventDefault(); void noter(); } };
	return (
		<Feuille titre={idee === undefined ? T.NOUVELLE[genre] : T.MODIFIER[genre]} quandFerme={renoncer}
			actions={<><Bouton onClick={renoncer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={enCours} onClick={() => void noter()}>{idee === undefined ? T.NOTER : T.ENREGISTRER}</Bouton></>}>
			<div className="feuille-idee">
				{idee === undefined && <Capsule nom={T.QUOI} valeur={genre} quand={setGenre} pleine choix={(['idee', 'accroche'] as const).map((valeur) => ({ valeur, texte: T.UNE[valeur] }))} />}
				<Champ nom={T.PHRASE} valeur={phrase} quand={(ecrite) => { setPhrase(ecrite); setErreur({}); }} max={NOM_CARACTERES} exemple={T.PHRASE_EXEMPLE[genre]} erreur={erreur.phrase ?? null} fige={enCours} auClavier={entree} focus />
				<Champ nom={T.NOTES} valeur={notes} quand={setNotes} lignes={4} max={IDEE_NOTES_CARACTERES} fige={enCours} />
				<Champ nom={T.ETIQUETTES} valeur={etiquettes} quand={setEtiquettes} aide={T.ETIQUETTES_AIDE} fige={enCours} auClavier={entree} />
				<Champ nom={T.LIEN} valeur={lien} quand={(ecrit) => { setLien(ecrit); setErreur({}); }} max={LIEN_CARACTERES} exemple={LIEN_EXEMPLE} erreur={erreur.lien ?? null} fige={enCours} auClavier={entree} />
			</div>
		</Feuille>
	);
}
