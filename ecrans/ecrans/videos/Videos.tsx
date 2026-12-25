// Les vidéos, en liste, en grille ou en colonnes. « À trier », « À finir », « Programmées » et « En ligne » en sont des points de départ.
import { Columns3, Grid2x2, List, LoaderCircle } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Capsule, type Choix } from '../../composants/Capsule.tsx';
import { Recherche } from '../../composants/Champ.tsx';
import { Liste } from '../../composants/Liste.tsx';
import { Poignee } from '../../composants/Poignee.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { aller, lienVideo, noterParametres, useRoute } from '../../coquille/route.ts';
import { useEtroit } from '../../coquille/useEtroit.ts';
import { lirePreference, noterPreference } from '../../donnees/preferences.ts';
import { prochaine } from '../../donnees/sorties.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { PREPARATION } from '../../textes/lancement.ts';
import { AFFICHAGE, AFFICHAGES, LARGEUR_APERCU, RECHERCHER, RETIRER_FILTRES, VIDE, VIDE_FILTRE, horsColonnes, nombreVideos } from '../../textes/videos.ts';
import { useAjout } from '../lancement/attente.ts';
import { LigneSortie } from '../sorties/LigneSortie.tsx';
import { Apercu } from './Apercu.tsx';
import { ATrier } from './ATrier.tsx';
import { BarreSelection } from './BarreSelection.tsx';
import { useClassement } from './classement.ts';
import { Colonnes } from './Colonnes.tsx';
import { filtrer, lireFiltres, nombreDeFiltres, type Vue } from './filtres.ts';
import { CarteVideo, LigneVideo } from './LigneVideo.tsx';
import { MenuFiltres, MenuTri, effacerFiltres } from './MenuFiltres.tsx';
import { noterOrdre } from './ordre.ts';
import './videos.css';

const VUES: Record<Vue, string> = { 'a-trier': TITRES.aTrier, finir: TITRES.finir, toutes: TITRES.toutes, programmees: TITRES.programmees, publiees: TITRES.publiees };
export type { Vue };
export const estVue = (vue: string): vue is Vue => Object.hasOwn(VUES, vue);

type Forme = 'liste' | 'grille' | 'colonnes';
const FORMES: Choix<Forme>[] = [{ valeur: 'liste', texte: AFFICHAGES.liste, icone: List }, { valeur: 'grille', texte: AFFICHAGES.grille, icone: Grid2x2 }, { valeur: 'colonnes', texte: AFFICHAGES.colonnes, icone: Columns3 }];

export function Videos({ vue }: { vue: Vue }) {
	const lues = useLecture({ type: 'videos' });
	const atelier = useLecture({ type: 'demarrage' }).donnees?.atelier;
	const listes = atelier?.fiche.listes ?? [];
	const ajout = useAjout();
	const enAjout = ajout !== null && ajout.erreur === null;
	const adresse = useRoute().parametres.toString();
	const filtres = useMemo(() => lireFiltres(new URLSearchParams(adresse), vue), [adresse, vue]);
	// Les colonnes n'ont de sens que pour ce qui suit des étapes.
	const formes = vue === 'finir' || vue === 'toutes' ? FORMES : FORMES.slice(0, 2);
	const [voulue, setVoulue] = useState(() => lirePreference('videos-forme'));
	const forme = formes.find(({ valeur }) => valeur === voulue)?.valeur ?? 'liste';
	const toutes = lues.donnees;
	const visibles = useMemo(() => filtrer(toutes ?? [], forme === 'colonnes' && vue === 'finir' ? ['finir', 'publiees'] : [vue], filtres), [toutes, vue, forme, filtres]);
	// null : rien n'a encore été choisi, la première vidéo l'est d'office, sauf à trier où le geste vise le lot.
	const [choix, setChoix] = useState<Set<string> | null>(null);
	const [focus, setFocus] = useState<string | null>(null);
	const choisi = visibles.some(({ id }) => id === focus) ? focus : visibles[0]?.id ?? null;
	const selection = useMemo(() => {
		const presentes = new Set(visibles.map(({ id }) => id));
		return new Set(choix === null ? (vue === 'a-trier' || choisi === null ? [] : [choisi]) : [...choix].filter((id) => presentes.has(id)));
	}, [visibles, choix, choisi, vue]);
	const maintenant = useMaintenant();
	const etroit = useEtroit();
	const { classer, retirer, enCours } = useClassement(toutes ?? [], listes);
	const ouvrir = (id: string) => {
		noterOrdre(visibles.map((video) => video.id), vue);
		aller(lienVideo(id, vue === 'programmees' ? 'sorties' : undefined));
	};
	const choisie = selection.size === 1 ? visibles.find(({ id }) => selection.has(id)) : undefined;
	const filtre = nombreDeFiltres(filtres) > 0 || filtres.mots !== '';
	// « À finir » montre aussi la colonne « En ligne », sans la compter.
	const comptees = vue === 'finir' ? visibles.filter(({ etape }) => etape.type !== 'publiee') : visibles;
	const hors = forme === 'colonnes' ? visibles.filter(({ etape }) => etape.type === 'a_trier' || etape.type === 'abandonnee').length : 0;

	const outils = (
		<>
			<Recherche nom={RECHERCHER} valeur={filtres.mots} quand={(q) => noterParametres({ q })} />
			<MenuFiltres vue={vue} filtres={filtres} listes={listes} sources={atelier?.sources ?? []} />
			<MenuTri vue={vue} tri={filtres.tri} />
			<Capsule nom={AFFICHAGE} valeur={forme} choix={formes} quand={(suivante) => { noterPreference('videos-forme', suivante); setVoulue(suivante); }} />
		</>
	);
	const commun = { choisi, quandChoisi: setFocus, quandOuvrir: ouvrir };
	const apercu = !etroit && forme !== 'colonnes' && choisie !== undefined;

	return (
		<Ecran titre={VUES[vue]} sousTitre={toutes && [nombreVideos(comptees.length - hors), hors > 0 ? horsColonnes(hors) : ''].filter(Boolean).join(', ')} outils={outils} className="videos">
			<div className="gauche">
				{vue === 'a-trier' && visibles.length > 0 && <ATrier ids={visibles.map(({ id }) => id)} listes={listes} classer={classer} enCours={enCours} />}
				<Zone etat={lues.etat} vide={visibles.length === 0} reessayer={lues.reessayer} siVide={enAjout ? <Message icone={LoaderCircle} tourne texte={PREPARATION} /> : filtre ? <Message texte={VIDE_FILTRE} action={<Bouton onClick={effacerFiltres}>{RETIRER_FILTRES}</Bouton>} /> : VIDE[vue]}>
					{forme === 'colonnes'
						? <Colonnes videos={visibles} listes={listes} selection={selection} choisir={setChoix} choisi={choisi} quandChoisi={setFocus} ouvrir={ouvrir} classer={classer} />
						: <Liste key={forme} nom={VUES[vue]} defile grille={forme === 'grille'} elements={visibles} cle={({ id }) => id} selection={selection} quandSelection={setChoix} {...commun}
							rendu={(video) => (forme === 'grille' ? <CarteVideo video={video} listes={listes} /> : vue === 'programmees' ? <LigneSortie sortie={prochaine(video)!} maintenant={maintenant} /> : <LigneVideo video={video} listes={listes} />)} />}
				</Zone>
				{selection.size > 0 && !apercu && <BarreSelection ids={[...selection]} listes={listes} programmees={vue === 'programmees'} classer={classer} retirer={retirer} enCours={enCours} />}
			</div>
			{apercu && <Apercu video={choisie} listes={listes} ouvrir={ouvrir} classer={classer} retirer={retirer} />}
			{apercu && <Poignee nom={LARGEUR_APERCU} garde="apercu" variable="--apercu" zone=".apercu" vers="gauche" min={220} max={520} />}
		</Ecran>
	);
}
