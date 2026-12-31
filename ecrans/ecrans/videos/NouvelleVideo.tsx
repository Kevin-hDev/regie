// Une vidéo qui part de rien ou d'une idée : son titre, sa liste d'étapes, son accroche et où la ranger.
import { Plus } from 'lucide-react';
import { useRef, useState } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { aller, lienMontage, lienVideo } from '../../coquille/route.ts';
import { useEtroit } from '../../coquille/useEtroit.ts';
import { dedans } from '../../donnees/dedans.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useDossier } from '../../donnees/dossierChoisi.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { Idee } from '../../plateforme/contrat/Idee.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';
import { RENONCER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/idees.ts';
import { NOUVEAU_MONTAGE } from '../../textes/montage.ts';
import '../idees/idees.css';

type Choix = { id: Id | null; nom: string };

const nomDuDossier = (lieu: string) => lieu.split(/[/\\]/).filter(Boolean).at(-1) ?? lieu;

type Autre = { /** Celui qui est choisi, s'il l'est. */ nom: string | null; choisir: () => void };

function Choisir({ nom, choix, valeur, quand, autre }: { nom: string; choix: Choix[]; valeur: Id | null; quand: (id: Id | null) => void; autre?: Autre }) {
	const ailleurs = autre?.nom != null;
	const entrees = choix.map((un) => ({ cle: un.id ?? '', texte: un.nom, coche: !ailleurs && un.id === valeur, faire: () => quand(un.id) }));
	if (autre) entrees.push({ cle: 'autre', texte: T.AUTRE_DOSSIER, coche: ailleurs, faire: autre.choisir });
	return (
		<>
			<dt>{fr(nom)}</dt>
			<dd><Menu nom={nom} texte={autre?.nom ?? choix.find(({ id }) => id === valeur)?.nom ?? ''} sections={[{ unSeul: true, entrees }]} /></dd>
		</>
	);
}

type Props = { /** Celle dont la vidéo part, s'il y en a une. */ idee?: Idee; accroches?: Idee[]; /** Créée avec son montage, qui s'ouvre aussitôt. */ montage?: boolean; quandFerme: () => void };

export function NouvelleVideo({ idee, accroches = [], montage = false, quandFerme }: Props) {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const atelier = useLecture({ type: 'demarrage' }).donnees?.atelier;
	const [titre, setTitre] = useState(idee?.note.phrase ?? '');
	const [liste, setListe] = useState<Id | null>(null);
	const [accroche, setAccroche] = useState<Id | null>(null);
	const dossier = useDossier();
	const [voulue, setSource] = useState<Id | null | undefined>(undefined);
	const [lieu, setLieu] = useState<string | null>(null);
	const [places, setPlaces] = useState(true);
	const plateforme = usePlateforme();
	const [erreur, setErreur] = useState<string | null>(null);
	const parti = useRef(false);
	const dUneAccroche = idee?.note.genre === 'accroche';
	const listes = atelier?.fiche.listes ?? [];
	// Celles du dossier de Régie sont déjà le premier choix.
	// Sans projet, le dossier choisi dans les réglages prend la place de celui de Régie.
	const sansProjet = atelier?.sans_projet.choisi ? atelier.sans_projet.montre : null;
	const rangements: Choix[] = [{ id: null, nom: sansProjet === null ? T.CHEZ_REGIE : nomDuDossier(sansProjet) }, ...(atelier?.sources.filter(({ presente, usage, decoupe, lieu }) => presente && usage === 'videos' && decoupe === 'dossier' && !dedans(lieu, atelier.lieu)).map(({ id, nom }) => ({ id, nom })) ?? [])];
	// Sans autre choix, elle naît dans le dossier que le menu montre.
	const source = voulue === undefined ? rangements.find(({ id }) => id === dossier?.id)?.id ?? null : voulue;
	const choisie = liste ?? listes[0]?.id;
	const chezRegie = source === null && lieu === null && sansProjet === null;
	// Le dossier où elle sera rangée, dit avant de créer.
	const naitra = lieu !== null ? nomDuDossier(lieu) : source === null ? atelier && nomDuDossier(atelier.sans_projet.montre) : atelier?.sources.find(({ id }) => id === source)?.nouvelles.montre;
	// Le dossier entier où elle ira quand il a été désigné, ici ou dans les réglages. Un chemin court est déjà dans son projet.
	const duProjet = atelier?.sources.find(({ id }) => id === source)?.nouvelles;
	const reel = lieu ?? (source === null ? sansProjet : duProjet?.choisi && /^([/\\]|[A-Za-z]:)/.test(duProjet.montre) ? duProjet.montre : null);
	const suivi = reel === null || atelier === undefined || atelier === null || dedans(reel, atelier.lieu) || atelier.sources.some((une) => une.lieu !== null && (une.lieu === reel || dedans(reel, une.lieu)));
	const ailleurs = async () => {
		try {
			const choisi = await plateforme.choisirDossier();
			if (choisi !== null) { setLieu(choisi); setErreur(null); }
		} catch (cause) {
			setErreur(enErreur(cause).message);
		}
	};
	const renoncer = () => { if (!parti.current) quandFerme(); };
	const creer = async () => {
		if (parti.current || choisie === undefined) return;
		if (titre.trim() === '') return setErreur(T.TITRE_VIDE);
		parti.current = true;
		try {
			const { video, action } = await agir({ type: 'creer_video', titre: titre.trim(), liste: choisie, idee: dUneAccroche ? null : idee?.id ?? null, accroche: dUneAccroche ? idee.id : accroche, source: lieu === null ? source : null, lieu, places: chezRegie || places, ...(montage && { montage }) });
			direAvecAnnuler(T.CREEE, { action });
			quandFerme();
			aller(montage ? lienMontage(video) : lienVideo(video, 'script'));
		} catch (cause) {
			setErreur(enErreur(cause).message);
		} finally {
			parti.current = false;
		}
	};
	return (
		<Feuille titre={idee ? T.EN_FAIRE_UNE_VIDEO : montage ? NOUVEAU_MONTAGE : T.NOUVELLE_VIDEO} quandFerme={renoncer}
			actions={<><Bouton onClick={renoncer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={enCours} onClick={() => void creer()}>{T.CREER}</Bouton></>}>
			<div className="feuille-idee">
				<Champ nom={T.TITRE_VIDEO} valeur={titre} quand={(ecrit) => { setTitre(ecrit); setErreur(null); }} max={NOM_CARACTERES} erreur={erreur} fige={enCours} focus
					auClavier={(evenement) => { if (evenement.key === 'Enter') { evenement.preventDefault(); void creer(); } }} />
				<dl className="fiche-lue">
					{listes.length > 1 && <Choisir nom={T.ETAPES} choix={listes} valeur={choisie ?? null} quand={setListe} />}
					{idee && !dUneAccroche && <Choisir nom={T.ACCROCHE} choix={[{ id: null, nom: T.SANS_ACCROCHE }, ...accroches.map(({ id, note }) => ({ id, nom: note.phrase }))]} valeur={accroche} quand={setAccroche} />}
					<Choisir nom={T.RANGER_DANS} choix={rangements} valeur={source} quand={(id) => { setSource(id); setLieu(null); setErreur(null); }} autre={{ nom: lieu && nomDuDossier(lieu), choisir: () => void ailleurs() }} />
				</dl>
				{!chezRegie && <Interrupteur nom={T.AVEC_PLACES} valeur={places} quand={setPlaces} />}
				<p className="discret petit">{fr(T.ceQuiSePasse(chezRegie || places, dUneAccroche || accroche !== null))}{naitra && <> {fr(T.rangeeDans(naitra))}</>}{!suivi && <> {fr(T.SERA_SUIVI)}</>}</p>
			</div>
		</Feuille>
	);
}

export function BoutonNouvelle({ genre, montage = false }: { genre?: 'fort'; montage?: boolean }) {
	const nom = montage ? NOUVEAU_MONTAGE : T.NOUVELLE_VIDEO;
	const [ouverte, setOuverte] = useState(false);
	const etroit = useEtroit();
	return (
		<>
			{etroit && !genre
				? <BoutonIcone icone={Plus} nom={nom} onClick={() => setOuverte(true)} />
				: <Bouton genre={genre} icone={Plus} onClick={() => setOuverte(true)}>{nom}</Bouton>}
			{ouverte && <NouvelleVideo montage={montage} quandFerme={() => setOuverte(false)} />}
		</>
	);
}
