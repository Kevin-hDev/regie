// La bande du temps d'une vidéo : son image, sa voix, sa musique et sa couverture, sous les outils de montage.
import { useState, type CSSProperties, type KeyboardEvent, type ReactNode } from 'react';
import { Infobulle } from '../../../composants/Infobulle.tsx';
import { sensDuZoom } from '../../../coquille/zoom.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import { IMAGES } from '../../../lecteur/bande.ts';
import { Piste, Pistes, balayer, type Repere } from '../../../lecteur/Pistes.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { FichierVu } from '../../../plateforme/contrat/FichierVu.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { RAIL } from '../../../textes/musique.ts';
import * as T from '../../../textes/video.ts';
import { MANQUES } from '../../../textes/videos.ts';
import type { MusiqueVideo } from '../musique/useMusique.ts';
import { couverturePosee } from '../regarde.ts';
import type { Cadre } from './montage.ts';
import { Outils, ZOOM_MAX, type GestesMontage } from './Outils.tsx';
import { PisteVoix } from './PisteVoix.tsx';
import { PistesMusique } from './PistesMusique.tsx';
import './bande.css';

type Props = {
	detail: VideoDetail; lecteur: Lecteur; reperes: Repere[]; marques: ReactNode; musique: MusiqueVideo; adresses: ReadonlyMap<Id, string>; cadre: Cadre; gestes: GestesMontage;
	/** Celui qu'on regarde. */ fichier: FichierVu;
	/** null : elles ne sont pas prêtes, ou le fichier n'en a pas. */ images: string[] | null;
	voix: { coupee: boolean; couper: () => void }; montrerPartie: (id: Id) => void; ouvrirVolet: (volet: 'musique' | 'couverture') => void; ouvrirHistorique: () => void;
};

export function Bande({ detail, lecteur, reperes, marques, musique, adresses, cadre, gestes, fichier, images, voix, montrerPartie, ouvrirVolet, ouvrirHistorique }: Props) {
	const plateforme = usePlateforme();
	const { aller } = useAnnulation();
	const [zoom, setZoom] = useState(1);
	const { vue, fiche } = detail;
	const couverture = couverturePosee(detail, plateforme.media);
	const manque = (piece: 'musique' | 'couverture') => vue.manque.some(({ quoi, maintenant }) => quoi === piece && maintenant);
	// Le clavier dans les pistes agrandit les pistes ; partout ailleurs, l'appli.
	const surTouche = (evenement: KeyboardEvent) => {
		const sens = sensDuZoom(evenement.nativeEvent);
		if (sens === null) return;
		evenement.preventDefault();
		evenement.stopPropagation();
		setZoom(sens === 0 ? 1 : Math.max(1, Math.min(ZOOM_MAX, sens > 0 ? zoom * 2 : zoom / 2)));
	};
	/** Un rail sans rien dedans mène au volet qui le remplit. Le trait en pointillé et la couleur : il manque à cette étape. */
	const railVide = (piece: 'musique' | 'couverture', texte: string) =>
		<button type="button" className={manque(piece) ? 'dans-rail a-poser' : 'dans-rail'} onClick={() => ouvrirVolet(piece)}><span>{manque(piece) ? MANQUES[piece] : texte}</span></button>;
	return (
		<Pistes lecteur={lecteur} reperes={reperes} marques={marques} zoom={zoom} surTouche={surTouche}
			outils={<Outils aller={(sens) => aller(sens, fiche.id)} ouvrirHistorique={ouvrirHistorique} gestes={gestes} choisi={musique.choisi !== null} zoom={zoom} agrandir={setZoom} />}>
			{fichier.genre === 'video' && (
				<Piste nom={T.PISTE_IMAGE} className="image" style={{ '--images': IMAGES } as CSSProperties}>
					{images === null ? <p className="dans-rail"><span>{T.SANS_APERCU}</span></p> : images.map((image, rang) => <img key={rang} src={image} alt="" />)}
					<div className="balayage" {...balayer(lecteur)} />
				</Piste>
			)}
			<PisteVoix key={fichier.chemin} video={fiche.id} fichier={fichier} nom={musique.choix === 'deja_dedans' ? T.PISTE_SON : T.PISTE_VOIX} sansSon={vue.mesures !== null && vue.mesures.codec_son === null} lecteur={lecteur} coupee={voix.coupee} couper={voix.couper} />
			{musique.pistes.length > 0
				? <PistesMusique musique={{ ...musique, titreDe: (morceau) => musique.morceaux.get(morceau)?.titre ?? null }} adresses={adresses} cadre={cadre} lecteur={lecteur} montrer={montrerPartie} />
				: <Piste nom={T.ONGLETS.musique} className="musique">{railVide('musique', RAIL[musique.choix])}</Piste>}
			<Piste nom={T.PISTE_COUVERTURE} className="couverture">
				{couverture === null ? railVide('couverture', T.SANS_COUVERTURE) : <Infobulle texte={T.OUVRIR_COUVERTURE}><button type="button" className="couverture-posee" aria-label={T.OUVRIR_COUVERTURE} onClick={() => ouvrirVolet('couverture')}><img src={couverture} alt="" /></button></Infobulle>}
			</Piste>
		</Pistes>
	);
}
