// La vidéo au centre, les volets à droite, la bande du temps en bas.
import { Scissors } from 'lucide-react';
import { useEffect, useId, useMemo, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Poignee } from '../../composants/Poignee.tsx';
import { Bandeau, Message, Zone } from '../../composants/Zone.tsx';
import { noterPlace, placeNotee } from '../../coquille/onglets.ts';
import { aller, lienMontage, noterParametres } from '../../coquille/route.ts';
import type { EtatLecture } from '../../donnees/useLecture.ts';
import { useBande } from '../../lecteur/bande.ts';
import { Lecteur } from '../../lecteur/Lecteur.tsx';
import { useLecteur } from '../../lecteur/useLecteur.ts';
import { useTouches } from '../../lecteur/useTouches.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import type { VideoDetail } from '../../plateforme/contrat/VideoDetail.ts';
import { useMelange } from '../../son/useMelange.ts';
import { MUSIQUE_AU_MONTAGE, OUVRIR_MONTAGE } from '../../textes/montage.ts';
import { retourA } from '../../textes/retours.ts';
import { horloge } from '../../textes/temps.ts';
import * as T from '../../textes/video.ts';
import { FICHIERS } from '../../textes/videos.ts';
import { Figes } from './controle/Figes.tsx';
import { VoletControle } from './controle/VoletControle.tsx';
import { ZonesCachees } from './controle/ZonesCachees.tsx';
import { VoletCouverture } from './couverture/VoletCouverture.tsx';
import { EcranVideo } from './EcranVideo.tsx';
import { VoletFichiers } from './fichiers/VoletFichiers.tsx';
import { Historique } from './historique/Historique.tsx';
import { Illisible } from './Illisible.tsx';
import { VoletLegende } from './legende/VoletLegende.tsx';
import { useMusique } from './musique/useMusique.ts';
import { usePose } from './musique/usePose.ts';
import { usePrise, type Prise } from './musique/usePrise.ts';
import { VoletMusique } from './musique/VoletMusique.tsx';
import { Onglets, estOnglet, premierOnglet, type Onglet } from './Onglets.tsx';
import { ParolesDuMontage } from './paroles/ParolesDuMontage.tsx';
import { VoletParoles } from './paroles/VoletParoles.tsx';
import { Bande } from './pistes/Bande.tsx';
import { useGestes } from './pistes/useGestes.ts';
import { couverturePosee, fichierDepart, fichierRegarde } from './regarde.ts';
import { PointImage } from './retours/PointImage.tsx';
import { useRetours } from './retours/useRetours.ts';
import { VoletRetours } from './retours/VoletRetours.tsx';
import { VoletScript } from './scripts/VoletScript.tsx';
import { VoletSorties } from './sorties/VoletSorties.tsx';
import { useCopie } from './useCopie.ts';
import './video.css';
import './volets.css';

/** La seconde de lecture, pour l'onglet qu'on quitte des yeux. */
const INSTANT = 'instant';
type Props = { detail: VideoDetail; etat: EtatLecture; reessayer: () => void; parametres: URLSearchParams };

export function Finition({ detail, etat, reessayer, parametres }: Props) {
	const { fiche, vue, fichiers } = detail;
	const plateforme = usePlateforme();
	const volet = useId();
	const demande = parametres.get('onglet');
	// Décidé en ouvrant la vidéo : ce qui se règle ensuite ne change pas de volet sous les doigts.
	const [premier] = useState(() => premierOnglet(vue));
	const onglet: Onglet = estOnglet(demande) ? demande : premier;
	const choisirOnglet = (nom: Onglet) => noterParametres({ onglet: nom });
	const [historique, setHistorique] = useState(false);
	const [zones, setZones] = useState<Reseau | null>(null);

	const [prises, setPrises] = useState<Prise[]>([]);
	const musique = useMusique(detail, onglet === 'musique' || prises.length > 0);
	const pose = usePose(fiche.id);
	// Des pistes jouent par-dessus la version sans musique ; sans elle, on regarde ce qui est déjà posé.
	const depart = musique.choix === 'ici' && musique.pistes.length > 0 ? fichierDepart(detail) : null;
	const fichier = depart ?? fichierRegarde(detail);
	const enPlace = vue.fichier === 'present';
	const copie = useCopie(fiche.id, fichier);
	const brute = copie.adresse ?? fichier?.adresse ?? null;
	const adresse = enPlace && brute !== null ? plateforme.media(brute) : null;
	const couverture = couverturePosee(detail, plateforme.media);
	const son = fichier?.genre === 'son';
	const { mesures } = vue;
	// Sans mesures, un fichier vidéo est supposé avoir une image.
	const avecImage = !son && mesures?.largeur !== null;
	const lecteur = useLecteur({ dureeConnue: mesures?.duree_s ?? null, imagesParS: mesures?.images_par_s, avecImage, departS: placeNotee(INSTANT) });
	// Tant que rien n'est chargé, le lecteur est à zéro : le noter perdrait la seconde à reprendre.
	useEffect(() => lecteur.suivre(() => { if ((lecteur.element()?.readyState ?? 0) >= 2) noterPlace(INSTANT, lecteur.instant()); }), [lecteur]);
	const lisible = adresse !== null && !lecteur.panne;
	const images = useBande(lisible && !son ? adresse : null);
	const retours = useRetours(fiche.id, fiche.retours, lecteur);
	const ecrire = () => { choisirOnglet('retours'); retours.ecrire(); };

	const { morceaux } = musique;
	const adresses = useMemo((): ReadonlyMap<Id, string> => new Map([...morceaux.values()].flatMap(({ id, adresse: lue }) => (lue === null ? [] : [[id, plateforme.media(lue)]]))), [morceaux, plateforme]);
	const melange = useMelange(lecteur, depart !== null && lisible ? { adresses, pistes: musique.pistes } : null);
	const cadre = { dureeS: lecteur.dureeS, dureeDe: musique.dureeDe };
	const prise = usePrise(musique, cadre, lecteur, prises, setPrises);
	const gestes = useGestes(musique, cadre, lecteur.instant);
	useTouches(lecteur, lisible ? { r: ecrire, ...(musique.pistes.length > 0 && { c: gestes.couper, Delete: gestes.supprimer, Backspace: gestes.supprimer }), ...(musique.choisi !== null && { Escape: musique.reculer }) } : {});

	// Le volume, pas le silence du lecteur : lui coupe aussi la musique.
	const [voixCoupee, setVoixCoupee] = useState(false);
	const element = lecteur.element();
	useEffect(() => { if (element !== null) element.volume = voixCoupee ? 0 : 1; }, [element, voixCoupee]);

	// Venu de l'écran Retours : la vidéo se place sur le retour demandé, une fois prête.
	const [voulu, setVoulu] = useState(() => parametres.get('retour'));
	useEffect(() => {
		if (voulu === null || (adresse !== null && !lecteur.pret && !lecteur.panne)) return;
		const retour = fiche.retours.find(({ id }) => id === voulu);
		if (retour) retours.montrer(retour);
		setVoulu(null);
		noterParametres({ retour: null });
	}, [voulu, lecteur.pret, lecteur.panne]);

	const montrer = (secondes: number) => { lecteur.pause(); lecteur.aller(secondes); };
	// Un exemple d'erreur ou une phrase trouvée mène à sa seconde, même dans la vidéo déjà ouverte.
	const instant = parametres.get('instant');
	/** Sans vidéo lisible, les paroles s'ouvrent quand même à cet endroit. */
	const [vise, setVise] = useState(0);
	useEffect(() => {
		if (instant === null || (adresse !== null && !lecteur.pret && !lecteur.panne)) return;
		if (Number.isFinite(Number(instant))) { montrer(Number(instant)); setVise(Number(instant)); }
		noterParametres({ instant: null });
	}, [instant, adresse, lecteur.pret, lecteur.panne]);

	const { brouillon, ouverte, montre } = retours;
	const saisi = ouverte && brouillon !== null && brouillon.id === null;
	const point = ouverte ? brouillon?.point : montre?.point;
	const rendre = () => document.querySelector<HTMLTextAreaElement>('.saisie-retour textarea')?.focus();
	const reperes = retours.liste.map((retour) => ({ cle: retour.id, instantS: retour.instant_s, nom: retourA(horloge(retour.instant_s), retour.texte), ouvert: retour.etat === 'ouvert', aller: () => { choisirOnglet('retours'); retours.montrer(retour); } }));
	const figes = detail.controle?.figes ?? [];
	const absence = <Message texte={FICHIERS[vue.fichier === 'present' ? 'aucun' : vue.fichier].quoiFaire} />;

	return (
		<EcranVideo detail={detail}>
			<Zone etat={etat} vide={false} siVide={null} reessayer={reessayer}>{null}</Zone>
			<Lecteur lecteur={lecteur} adresse={adresse} affiche={couverture ?? (vue.affiche && plateforme.media(vue.affiche))} son={son} absence={absence}
				illisible={<Illisible travail={copie.travail} erreur={copie.erreur} preparer={copie.preparer} arreter={copie.arreter} recharger={lecteur.recharger} />}
				quandTouche={saisi && !son ? (ou) => { retours.changer({ ...brouillon, point: ou }); rendre(); } : undefined}>
				{lisible && !son && point && <PointImage point={point} deplacer={saisi ? (ou) => retours.changer({ ...brouillon, point: ou }) : undefined} rendre={rendre} />}
				{lisible && !son && zones !== null && <ZonesCachees reseau={zones} />}
			</Lecteur>
			<aside className="inspecteur" aria-label={T.INSPECTEUR}>
				<Onglets volet={volet} onglet={onglet} retours={vue.retours_ouverts} choisir={(nom) => { if (nom === 'musique') musique.choisir(null); choisirOnglet(nom); }} />
				<div id={volet} className="volet defile" role="tabpanel" aria-label={T.ONGLETS[onglet]}>
					{onglet === 'musique' && vue.montage && <Message icone={Scissors} texte={MUSIQUE_AU_MONTAGE} action={<Bouton genre="fort" onClick={() => aller(lienMontage(fiche.id))}>{OUVRIR_MONTAGE}</Bouton>} />}
					{onglet === 'musique' && !vue.montage && <VoletMusique musique={musique} pose={pose} prise={prise} cadre={cadre} lecteur={lecteur} supprimer={gestes.supprimer} etatMelange={melange.etat} reessayer={melange.reessayer} />}
					{onglet === 'couverture' && <VoletCouverture video={fiche.id} lecteur={lecteur} avecImage={lisible && avecImage && lecteur.pret} format={avecImage ? (mesures?.largeur && mesures.hauteur ? mesures.largeur / mesures.hauteur : lecteur.format) : null} posee={couverture} />}
					{onglet === 'legende' && <VoletLegende detail={detail} />}
					{onglet === 'retours' && <VoletRetours retours={retours} lisible={lisible} image={lisible && !son} />}
					{onglet === 'controle' && <VoletControle detail={detail} ouvrirVolet={choisirOnglet} montrer={lisible ? montrer : null} zones={zones} poserZones={setZones} />}
					{onglet === 'sorties' && <VoletSorties detail={detail} />}
					{onglet === 'paroles' && <ParolesDuMontage video={fiche.id} />}
					{onglet === 'paroles' && <VoletParoles video={fiche.id} lecteur={lecteur} lisible={lisible} vise={vise} />}
					{onglet === 'script' && <VoletScript detail={detail} demande={parametres.get('fichier')} />}
					{onglet === 'fichiers' && (fichiers.length === 0 && !enPlace ? <Bandeau texte={FICHIERS[vue.fichier === 'present' ? 'aucun' : vue.fichier].quoiFaire} /> : <VoletFichiers detail={detail} regarde={fichier?.chemin ?? null} />)}
				</div>
			</aside>
			<Poignee nom={T.LARGEUR_VOLET} garde="inspecteur" variable="--inspecteur" zone=".inspecteur" vers="gauche" min={260} max={520} />
			{lisible && fichier !== null && (
				<>
					<Bande detail={detail} lecteur={lecteur} reperes={reperes} marques={!son && figes.length > 0 && <Figes video={fiche.id} figes={figes} dureeS={lecteur.dureeS} montrer={montrer} />} musique={musique} adresses={adresses} cadre={cadre} gestes={gestes} fichier={fichier} images={images}
						voix={{ coupee: voixCoupee, couper: () => setVoixCoupee(!voixCoupee) }} montrerPartie={(id) => { musique.choisir(id); choisirOnglet('musique'); }} ouvrirVolet={choisirOnglet} ouvrirHistorique={() => setHistorique(true)} />
					<Poignee nom={T.HAUTEUR_PISTES} garde="pistes" variable="--pistes-haut" zone=".pistes" vers="haut" min={120} max={560} />
				</>
			)}
			{historique && <Historique video={fiche.id} fermer={() => setHistorique(false)} />}
		</EcranVideo>
	);
}
