// La vidéo au centre, les volets à droite, la bande du temps en bas.
import { useEffect, useId, useState, type CSSProperties } from 'react';
import { Capsule } from '../../composants/Capsule.tsx';
import { Poignee } from '../../composants/Poignee.tsx';
import { Bandeau, Message, Zone } from '../../composants/Zone.tsx';
import { noterParametres } from '../../coquille/route.ts';
import type { EtatLecture } from '../../donnees/useLecture.ts';
import { IMAGES, useBande } from '../../lecteur/bande.ts';
import { Lecteur } from '../../lecteur/Lecteur.tsx';
import { Piste, Pistes, balayer } from '../../lecteur/Pistes.tsx';
import { useLecteur } from '../../lecteur/useLecteur.ts';
import { useTouches } from '../../lecteur/useTouches.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { VideoDetail } from '../../plateforme/contrat/VideoDetail.ts';
import { retourA } from '../../textes/retours.ts';
import { horloge } from '../../textes/temps.ts';
import * as T from '../../textes/video.ts';
import { FICHIERS } from '../../textes/videos.ts';
import { EcranVideo } from './EcranVideo.tsx';
import { VoletFichiers } from './fichiers/VoletFichiers.tsx';
import { Illisible } from './Illisible.tsx';
import { fichierRegarde } from './regarde.ts';
import { PointImage } from './retours/PointImage.tsx';
import { useRetours } from './retours/useRetours.ts';
import { VoletRetours } from './retours/VoletRetours.tsx';
import { VoletScript } from './scripts/VoletScript.tsx';
import { useCopie } from './useCopie.ts';
import './video.css';
import './volets.css';

type Onglet = keyof typeof T.ONGLETS;
const estOnglet = (nom: string | null): nom is Onglet => nom !== null && Object.hasOwn(T.ONGLETS, nom);
type Props = { detail: VideoDetail; etat: EtatLecture; reessayer: () => void; parametres: URLSearchParams };

export function Finition({ detail, etat, reessayer, parametres }: Props) {
	const { fiche, vue, fichiers } = detail;
	const plateforme = usePlateforme();
	const volet = useId();
	const demande = parametres.get('onglet');
	const onglet: Onglet = estOnglet(demande) ? demande : 'retours';
	const choisirOnglet = (nom: Onglet) => noterParametres({ onglet: nom });

	const fichier = fichierRegarde(detail);
	const enPlace = vue.fichier === 'present';
	const copie = useCopie(fiche.id, fichier?.chemin ?? null);
	const brute = copie.adresse ?? fichier?.adresse ?? null;
	const adresse = enPlace && brute !== null ? plateforme.media(brute) : null;
	const son = fichier?.genre === 'son';
	const { mesures } = vue;
	// Sans mesures, un fichier vidéo est supposé avoir une image.
	const lecteur = useLecteur({ dureeConnue: mesures?.duree_s ?? null, imagesParS: mesures?.images_par_s, avecImage: !son && mesures?.largeur !== null });
	const lisible = adresse !== null && !lecteur.panne;
	const images = useBande(lisible && !son ? adresse : null);
	const retours = useRetours(fiche.id, fiche.retours, lecteur);
	const ecrire = () => { choisirOnglet('retours'); retours.ecrire(); };
	useTouches(lecteur, lisible ? { r: ecrire } : {});

	// Venu de l'écran Retours : la vidéo se place sur le retour demandé, une fois prête.
	const [voulu, setVoulu] = useState(() => parametres.get('retour'));
	useEffect(() => {
		if (voulu === null || (adresse !== null && !lecteur.pret && !lecteur.panne)) return;
		const retour = fiche.retours.find(({ id }) => id === voulu);
		if (retour) retours.montrer(retour);
		setVoulu(null);
		noterParametres({ retour: null });
	}, [voulu, lecteur.pret, lecteur.panne]);

	const { brouillon, ouverte, montre } = retours;
	const saisi = ouverte && brouillon !== null && brouillon.id === null;
	const point = ouverte ? brouillon?.point : montre?.point;
	const rendre = () => document.querySelector<HTMLTextAreaElement>('.saisie-retour textarea')?.focus();
	const reperes = retours.liste.map((retour) => ({ cle: retour.id, instantS: retour.instant_s, nom: retourA(horloge(retour.instant_s), retour.texte), ouvert: retour.etat === 'ouvert', aller: () => { choisirOnglet('retours'); retours.montrer(retour); } }));
	const absence = <Message texte={FICHIERS[vue.fichier === 'present' ? 'aucun' : vue.fichier].quoiFaire} />;

	return (
		<EcranVideo detail={detail}>
			<Zone etat={etat} vide={false} siVide={null} reessayer={reessayer}>{null}</Zone>
			<Lecteur lecteur={lecteur} adresse={adresse} affiche={vue.affiche && plateforme.media(vue.affiche)} son={son} absence={absence}
				illisible={<Illisible travail={copie.travail} erreur={copie.erreur} preparer={copie.preparer} arreter={copie.arreter} recharger={lecteur.recharger} />}
				quandTouche={saisi && !son ? (ou) => { retours.changer({ ...brouillon, point: ou }); rendre(); } : undefined}>
				{lisible && !son && point && <PointImage point={point} deplacer={saisi ? (ou) => retours.changer({ ...brouillon, point: ou }) : undefined} rendre={rendre} />}
			</Lecteur>
			<aside className="inspecteur" aria-label={T.INSPECTEUR}>
				<Capsule pleine nom={T.VOLETS} onglets={volet} valeur={onglet} quand={choisirOnglet} choix={(Object.keys(T.ONGLETS) as Onglet[]).map((valeur) => ({ valeur, texte: T.ONGLETS[valeur], compte: valeur === 'retours' ? vue.retours_ouverts : undefined }))} />
				<div id={volet} className="volet defile" role="tabpanel" aria-label={T.ONGLETS[onglet]}>
					{onglet === 'retours' && <VoletRetours retours={retours} lisible={lisible} image={lisible && !son} />}
					{onglet === 'script' && <VoletScript detail={detail} demande={parametres.get('fichier')} />}
					{onglet === 'fichiers' && (fichiers.length === 0 && !enPlace ? <Bandeau texte={FICHIERS[vue.fichier === 'present' ? 'aucun' : vue.fichier].quoiFaire} /> : <VoletFichiers detail={detail} regarde={fichier?.chemin ?? null} />)}
				</div>
			</aside>
			<Poignee nom={T.LARGEUR_VOLET} garde="inspecteur" variable="--inspecteur" zone=".inspecteur" vers="gauche" min={260} max={520} />
			{lisible && (
				<Pistes lecteur={lecteur} reperes={reperes}>
					{!son && (
						<Piste nom={T.PISTE_IMAGE} className="image" style={{ '--images': IMAGES } as CSSProperties}>
							{images === null ? <p className="dans-rail">{T.SANS_APERCU}</p> : images.map((image, rang) => <img key={rang} src={image} alt="" />)}
							<div className="balayage" {...balayer(lecteur)} />
						</Piste>
					)}
				</Pistes>
			)}
		</EcranVideo>
	);
}
