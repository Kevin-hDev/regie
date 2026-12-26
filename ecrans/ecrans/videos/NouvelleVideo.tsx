// Une vidéo qui part de rien ou d'une idée : son titre, sa liste d'étapes, son accroche et où la ranger.
import { Plus } from 'lucide-react';
import { useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { aller, lienVideo } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { Idee } from '../../plateforme/contrat/Idee.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { RENONCER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/idees.ts';
import '../idees/idees.css';

type Choix = { id: Id | null; nom: string };

/** `lieu` est à l'intérieur de `dossier`, sur Mac comme sous Windows. */
const dedans = (lieu: string | null, dossier: string) => lieu !== null && lieu.startsWith(dossier) && /^[/\\]/.test(lieu.slice(dossier.length));

function Choisir({ nom, choix, valeur, quand }: { nom: string; choix: Choix[]; valeur: Id | null; quand: (id: Id | null) => void }) {
	return (
		<>
			<dt>{fr(nom)}</dt>
			<dd><Menu nom={nom} texte={choix.find(({ id }) => id === valeur)?.nom ?? ''} sections={[{ unSeul: true, entrees: choix.map((un) => ({ cle: un.id ?? '', texte: un.nom, coche: un.id === valeur, faire: () => quand(un.id) })) }]} /></dd>
		</>
	);
}

type Props = { /** Celle dont la vidéo part, s'il y en a une. */ idee?: Idee; accroches?: Idee[]; quandFerme: () => void };

export function NouvelleVideo({ idee, accroches = [], quandFerme }: Props) {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const atelier = useLecture({ type: 'demarrage' }).donnees?.atelier;
	const [titre, setTitre] = useState(idee?.note.phrase ?? '');
	const [liste, setListe] = useState<Id | null>(null);
	const [accroche, setAccroche] = useState<Id | null>(null);
	const [source, setSource] = useState<Id | null>(null);
	const [erreur, setErreur] = useState<string | null>(null);
	const parti = useRef(false);
	const dUneAccroche = idee?.note.genre === 'accroche';
	const listes = atelier?.fiche.listes ?? [];
	// Celles du dossier de Régie sont déjà le premier choix.
	const rangements: Choix[] = [{ id: null, nom: T.CHEZ_REGIE }, ...(atelier?.sources.filter(({ presente, decoupe, lieu }) => presente && decoupe === 'dossier' && !dedans(lieu, atelier.lieu)).map(({ id, nom }) => ({ id, nom })) ?? [])];
	const choisie = liste ?? listes[0]?.id;
	const renoncer = () => { if (!parti.current) quandFerme(); };
	const creer = async () => {
		if (parti.current || choisie === undefined) return;
		if (titre.trim() === '') return setErreur(T.TITRE_VIDE);
		parti.current = true;
		try {
			const { video, action } = await agir({ type: 'creer_video', titre: titre.trim(), liste: choisie, idee: dUneAccroche ? null : idee?.id ?? null, accroche: dUneAccroche ? idee.id : accroche, source });
			direAvecAnnuler(T.CREEE, { action });
			quandFerme();
			aller(lienVideo(video, 'script'));
		} catch (cause) {
			setErreur(enErreur(cause).message);
		} finally {
			parti.current = false;
		}
	};
	return (
		<Feuille titre={idee ? T.EN_FAIRE_UNE_VIDEO : T.NOUVELLE_VIDEO} quandFerme={renoncer}
			actions={<><Bouton onClick={renoncer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={enCours} onClick={() => void creer()}>{T.CREER}</Bouton></>}>
			<div className="feuille-idee">
				<Champ nom={T.TITRE_VIDEO} valeur={titre} quand={(ecrit) => { setTitre(ecrit); setErreur(null); }} max={NOM_CARACTERES} erreur={erreur} fige={enCours} focus
					auClavier={(evenement) => { if (evenement.key === 'Enter') { evenement.preventDefault(); void creer(); } }} />
				<dl className="fiche-lue">
					{listes.length > 1 && <Choisir nom={T.ETAPES} choix={listes} valeur={choisie ?? null} quand={setListe} />}
					{idee && !dUneAccroche && <Choisir nom={T.ACCROCHE} choix={[{ id: null, nom: T.SANS_ACCROCHE }, ...accroches.map(({ id, note }) => ({ id, nom: note.phrase }))]} valeur={accroche} quand={setAccroche} />}
					{rangements.length > 1 && <Choisir nom={T.RANGER_DANS} choix={rangements} valeur={source} quand={setSource} />}
				</dl>
				<p className="discret petit">{fr(dUneAccroche || accroche !== null ? T.CE_QUI_SE_PASSE : T.SANS_ACCROCHE_DIT)}</p>
			</div>
		</Feuille>
	);
}

export function BoutonNouvelle({ genre }: { genre?: 'fort' }) {
	const [ouverte, setOuverte] = useState(false);
	return (
		<>
			<Bouton genre={genre} icone={Plus} onClick={() => setOuverte(true)}>{T.NOUVELLE_VIDEO}</Bouton>
			{ouverte && <NouvelleVideo quandFerme={() => setOuverte(false)} />}
		</>
	);
}
