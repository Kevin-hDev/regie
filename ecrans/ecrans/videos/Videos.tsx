// Les vidéos, en liste, en grille ou en colonnes. « À trier », « À finir », « Prêtes », « Programmées » et « En ligne » en sont des points de départ.
import { Columns3, Grid2x2, List, LoaderCircle } from 'lucide-react';
import { useMemo, useState, type MouseEvent } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Capsule, type Choix } from '../../composants/Capsule.tsx';
import { Recherche } from '../../composants/Champ.tsx';
import { Liste } from '../../composants/Liste.tsx';
import { MenuContextuel, pointDe, type Point } from '../../composants/MenuContextuel.tsx';
import { Poignee } from '../../composants/Poignee.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { aller, lienMontage, lienVideo, noterParametres, useRoute } from '../../coquille/route.ts';
import { useEtroit } from '../../coquille/useEtroit.ts';
import { useGestesOnglets } from '../../coquille/useGestesOnglets.ts';
import { lirePreference, noterPreference } from '../../donnees/preferences.ts';
import { prochaine } from '../../donnees/sorties.ts';
import { useDossier, useVideos } from '../../donnees/dossierChoisi.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import { virgules } from '../../langue/ponctuation.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { PREPARATION } from '../../textes/lancement.ts';
import { dossierVide } from '../../textes/coquille.ts';
import { AFFICHAGE, AFFICHAGES, LARGEUR_APERCU, RECHERCHER, RETIRER_FILTRES, VIDE, VIDE_FILTRE, choisies, horsColonnes, nombreVideos } from '../../textes/videos.ts';
import { useAjout } from '../lancement/attente.ts';
import { LigneSortie } from '../sorties/LigneSortie.tsx';
import { Apercu } from './Apercu.tsx';
import { ATrier } from './ATrier.tsx';
import { BarreSelection } from './BarreSelection.tsx';
import { useClassement } from './classement.ts';
import { Colonnes } from './Colonnes.tsx';
import { estDans, estSous, finDuChemin, lieuDe } from './dossiers.ts';
import { filtrer, garder, lireFiltres, nombreDeFiltres, suivie, type Vue } from './filtres.ts';
import { CarteVideo, LigneVideo } from './LigneVideo.tsx';
import { sectionsMenu } from './menuVideo.ts';
import { useDupliquer } from './useDupliquer.ts';
import { MenuFiltres, MenuTri, effacerFiltres, sectionsDossiers } from './MenuFiltres.tsx';
import { useMonter } from '../montage/useMonter.ts';
import { BoutonNouvelle } from './NouvelleVideo.tsx';
import { noterOrdre } from './ordre.ts';
import { useChoix } from './useChoix.ts';
import './videos.css';
import { OUVRIR_MONTAGE } from '../../textes/montage.ts';

const VUES: Record<Vue, string> = { montages: TITRES.montages, 'a-trier': TITRES.aTrier, finir: TITRES.finir, pretes: TITRES.pretes, toutes: TITRES.toutes, programmees: TITRES.programmees, publiees: TITRES.publiees };
export type { Vue };
export const estVue = (vue: string): vue is Vue => Object.hasOwn(VUES, vue);

const AUCUNE_LISTE: ListeEtapes[] = [];
type Forme = 'liste' | 'grille' | 'colonnes';
const FORMES: Choix<Forme>[] = [{ valeur: 'liste', texte: AFFICHAGES.liste, icone: List }, { valeur: 'grille', texte: AFFICHAGES.grille, icone: Grid2x2 }, { valeur: 'colonnes', texte: AFFICHAGES.colonnes, icone: Columns3 }];

export function Videos({ vue }: { vue: Vue }) {
	const lues = useVideos();
	const dossier = useDossier();
	const atelier = useLecture({ type: 'demarrage' }).donnees?.atelier;
	const listes = atelier?.fiche.listes ?? AUCUNE_LISTE;
	const ajout = useAjout();
	const enAjout = ajout !== null && ajout.erreur === null;
	const adresse = useRoute().parametres.toString();
	const filtres = useMemo(() => {
		const lus = lireFiltres(new URLSearchParams(adresse), vue);
		// Un retour en arrière peut ramener un sous-dossier d'un autre dossier que celui choisi.
		return lus.dossier !== null && dossier !== null && !estSous(lus.dossier, dossier.id) ? { ...lus, dossier: null } : lus;
	}, [adresse, vue, dossier]);
	// Les colonnes n'ont de sens que pour ce qui suit des étapes.
	const formes = vue === 'finir' || vue === 'toutes' ? FORMES : FORMES.slice(0, 2);
	const [voulue, setVoulue] = useState(() => lirePreference('videos-forme'));
	const forme = formes.find(({ valeur }) => valeur === voulue)?.valeur ?? 'liste';
	const toutes = lues.donnees;
	// Sans le filtre de dossier : c'est là-dedans que son menu compte.
	const partout = useMemo(() => filtrer(toutes ?? [], forme === 'colonnes' && vue === 'finir' ? suivie : garder(vue, listes), { ...filtres, dossier: null }), [toutes, listes, vue, forme, filtres]);
	const visibles = useMemo(() => (filtres.dossier === null ? partout : partout.filter((video) => estDans(video, filtres.dossier!))), [partout, filtres.dossier]);
	const sources = dossier === null ? atelier?.sources ?? [] : [dossier];
	const dossiers = sectionsDossiers(partout, sources, filtres.dossier);
	const { regardee, regarder, selection, choisir } = useChoix(visibles, { vue, adresse: `${dossier?.id ?? ''}?${adresse}`, enColonnes: forme === 'colonnes' });
	const maintenant = useMaintenant();
	const etroit = useEtroit();
	const classement = useClassement(toutes ?? [], listes);
	const gestes = useGestesOnglets();
	const ouvrir = (id: string, aCote = false) => {
		noterOrdre(visibles.map((video) => video.id), vue);
		const adresse = vue === 'montages' ? lienMontage(id) : lienVideo(id, vue === 'programmees' ? 'sorties' : undefined);
		if (aCote) gestes.ouvrir(adresse, { choisir: false });
		else aller(adresse);
	};
	const { monter } = useMonter();
	const dupliquer = useDupliquer();
	const filtre = nombreDeFiltres(filtres) > 0 || filtres.mots !== '';
	// En colonnes, « À finir » montre aussi les prêtes et « En ligne », pour y glisser une vidéo, sans les compter.
	const comptees = vue === 'finir' ? visibles.filter(garder('finir', listes)) : visibles;
	const hors = forme === 'colonnes' ? visibles.filter(({ etape }) => etape.type === 'a_trier' || etape.type === 'abandonnee').length : 0;

	// Une vidéo créée commence à la première étape : ailleurs, elle n'apparaîtrait pas.
	const creable = vue === 'finir' || vue === 'toutes';
	const aucune = toutes?.length === 0;

	const outils = (
		<>
			<Recherche nom={RECHERCHER} valeur={filtres.mots} quand={(q) => noterParametres({ q })} />
			<MenuFiltres vue={vue} filtres={filtres} listes={listes} dossiers={vue === 'a-trier' ? [] : dossiers} />
			<MenuTri vue={vue} tri={filtres.tri} />
			<Capsule nom={AFFICHAGE} valeur={forme} choix={formes} quand={(suivante) => { noterPreference('videos-forme', suivante); setVoulue(suivante); choisir(null); }} />
			{creable && !aucune && <BoutonNouvelle />}
			{vue === 'montages' && visibles.length > 0 && <BoutonNouvelle montage />}
		</>
	);
	const apercu = !etroit && forme !== 'colonnes' && regardee !== undefined;

	const [menu, setMenu] = useState<{ point: Point; ids: string[] } | null>(null);
	const surMenu = (evenement: MouseEvent, id: string) => {
		evenement.preventDefault();
		regarder(id);
		if (forme === 'colonnes' && !selection.has(id)) choisir(new Set([id]));
		setMenu({ point: pointDe(evenement), ids: selection.has(id) ? [...selection] : [id] });
	};
	const commun = { choisi: regardee?.id ?? null, quandChoisi: regarder, quandOuvrir: ouvrir, selection, quandSelection: choisir, quandMenu: surMenu };
	const visees = visibles.filter(({ id }) => menu?.ids.includes(id));
	const nomLieu = (video: VideoVue) => (vue === 'a-trier' ? finDuChemin(video.dossier) || sources.find(({ id }) => id === video.source)?.nom : undefined);

	return (
		<Ecran titre={VUES[vue]} sousTitre={toutes && virgules([nombreVideos(comptees.length - hors), hors > 0 && horsColonnes(hors)])} outils={outils} className="videos">
			<div className="gauche">
				{vue === 'a-trier' && partout.length > 0 && <ATrier ids={visibles.map(({ id }) => id)} selection={selection} choisir={choisir} dossier={filtres.dossier} dossiers={dossiers} listes={listes} classement={classement} />}
				<Zone etat={lues.etat} vide={visibles.length === 0} reessayer={lues.reessayer} siVide={enAjout ? <Message icone={LoaderCircle} tourne texte={PREPARATION} /> : filtre ? <Message texte={VIDE_FILTRE} action={<Bouton onClick={effacerFiltres}>{RETIRER_FILTRES}</Bouton>} /> : creable && aucune ? <Message texte={dossier === null ? VIDE.toutes : dossierVide(dossier.nom)} action={<BoutonNouvelle genre="fort" />} /> : vue === 'montages' ? <Message texte={VIDE.montages} action={<BoutonNouvelle genre="fort" montage />} /> : VIDE[vue]}>
					{forme === 'colonnes'
						? <Colonnes videos={visibles} listes={listes} selection={selection} choisir={choisir} choisi={regardee?.id ?? null} quandChoisi={regarder} ouvrir={ouvrir} classer={classement.classer} quandMenu={surMenu} />
						: <Liste key={forme} nom={VUES[vue]} defile grille={forme === 'grille'} elements={visibles} cle={({ id }) => id} cases={vue === 'a-trier' || etroit ? 'toujours' : 'discretes'} ouvrirAuClic={etroit} {...commun}
							rendu={(video) => (forme === 'grille' ? <CarteVideo video={video} listes={listes} lieu={nomLieu(video)} /> : vue === 'programmees' ? <LigneSortie sortie={prochaine(video)!} maintenant={maintenant} /> : <LigneVideo video={video} listes={listes} lieu={nomLieu(video)} />)} />}
				</Zone>
				{vue !== 'a-trier' && selection.size > 0 && <BarreSelection ids={[...selection]} listes={listes} programmees={vue === 'programmees'} montages={vue === 'montages'} classement={classement}
					toutChoisir={forme === 'colonnes' ? undefined : { toutes: selection.size === visibles.length, quand: (tout) => choisir(new Set(tout ? visibles.map(({ id }) => id) : [])) }} />}
			</div>
			{apercu && <Apercu video={regardee} listes={listes} ouvrir={ouvrir} texte={vue === 'montages' ? OUVRIR_MONTAGE : undefined} classement={classement} sortir={vue === 'montages' && selection.size === 0} />}
			{apercu && <Poignee nom={LARGEUR_APERCU} garde="apercu" variable="--apercu" zone=".apercu" vers="gauche" min={220} max={520} />}
			{menu && visees.length > 0 && <MenuContextuel nom={visees.length === 1 ? visees[0].titre : choisies(visees.length)} point={menu.point} fermer={() => setMenu(null)} sections={sectionsMenu(visees, {
				listes, classement, ouvrir, monter, dupliquer,
				dossier: forme === 'colonnes' ? null : { voisines: visibles.filter((video) => lieuDe(video) === lieuDe(visees[0])), choisir: (ids) => choisir(new Set([...selection, ...ids])) },
			})} />}
		</Ecran>
	);
}
