// Des images de la vidéo sous les boutons d'un réseau, pour dire si quelque chose y est caché.
import { useState, type CSSProperties } from 'react';
import { ditDuMoteur, enSuite } from '../../../langue/dire.ts';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Capsule } from '../../../composants/Capsule.tsx';
import { Feuille } from '../../../composants/Feuille.tsx';
import { Zone } from '../../../composants/Zone.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import { virgules } from '../../../langue/ponctuation.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import { PLANCHE_IMAGES } from '../../../plateforme/contrat/bornes.ts';
import type { Compte } from '../../../plateforme/contrat/Compte.ts';
import type { ImagePlanche } from '../../../plateforme/contrat/ImagePlanche.ts';
import { RESEAUX } from '../../../plateforme/contrat/reseaux.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import type { Verdict } from '../../../plateforme/contrat/Verdict.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { nomReseau } from '../../../textes/controle.ts';
import { RESEAUX as NOMS, fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/zones.ts';
import { fichierRegarde } from '../regarde.ts';
import { ZonesCachees, zonesDe } from './ZonesCachees.tsx';

const CONNUS = RESEAUX.filter(({ zones }) => zones.length > 0);

function Vignette({ image, reseau }: { image: ImagePlanche | undefined; reseau: Reseau }) {
	const plateforme = usePlateforme();
	return (
		<figure>
			<div className="vignette">{image && <><img src={plateforme.media(image.adresse)} alt={fr(T.imageA(image.instant_s))} /><ZonesCachees reseau={reseau} /></>}</div>
			<figcaption className="discret">{image ? fr(T.imageA(image.instant_s)) : '\u00a0'}</figcaption>
		</figure>
	);
}

type Props = { detail: VideoDetail; compte: Compte | null; vises: Reseau[]; /** Faux tant que Régie ne peut pas noter la réponse : la vidéo vient de changer, elle se mesure. */ notable: boolean; enCours: boolean; fermer: () => void; juger: (verdict: Verdict) => Promise<boolean>; poser: (reseau: Reseau) => void };

export function Planche({ detail, compte, vises, notable, enCours, fermer, juger, poser }: Props) {
	const choix = [...CONNUS].sort((un, autre) => Number(vises.includes(autre.reseau)) - Number(vises.includes(un.reseau)));
	const [reseau, setReseau] = useState<Reseau>(choix[0].reseau);
	const { donnees: images, etat, reessayer } = useLecture({ type: 'planche', video: detail.fiche.id }, { trace: fichierRegarde(detail)?.adresse ?? undefined });
	const { reserve, lu_le } = CONNUS.find((connu) => connu.reseau === reseau)!;
	const inconnus = vises.filter((vise) => zonesDe(vise).length === 0);
	const { mesures } = detail.vue;
	const format = mesures?.largeur && mesures.hauteur ? mesures.largeur / mesures.hauteur : 9 / 16;
	const renoncer = () => { if (!enCours) fermer(); };
	const dire = async (verdict: Verdict) => { if (await juger(verdict)) fermer(); };
	return (
		<Feuille large titre={T.TITRE} quandFerme={renoncer} actions={<>
			<Bouton onClick={() => poser(reseau)}>{T.POSER}</Bouton>
			<Bouton disabled={images === undefined || !notable} enCours={enCours} onClick={() => void dire('present')}>{T.QUELQUE_CHOSE}</Bouton>
			<Bouton genre="fort" disabled={images === undefined || !notable} enCours={enCours} onClick={() => void dire('bon')}>{T.RIEN_DE_CACHE}</Bouton>
		</>}>
			<p className="discret">{fr(T.AIDE)}</p>
			<Capsule nom={T.RESEAU} valeur={reseau} quand={setReseau} choix={choix.map((connu) => ({ valeur: connu.reseau, texte: NOMS[connu.reseau] }))} />
			<Zone etat={etat} vide={images === undefined && etat.erreur !== null || images?.length === 0} siVide={T.AUCUNE_IMAGE} reessayer={reessayer}>
				<div className="planche" aria-busy={images === undefined || undefined} style={{ '--format': format } as CSSProperties}>
					{Array.from({ length: images?.length ?? PLANCHE_IMAGES }, (_, rang) => <Vignette key={rang} image={images?.[rang]} reseau={reseau} />)}
				</div>
			</Zone>
			<p className="discret petit">{fr(enSuite(ditDuMoteur(reserve), T.luLe(lu_le)))}</p>
			{inconnus.length > 0 && <p className="discret petit">{fr(T.sansZones(virgules(inconnus.map((vise) => nomReseau(vise, compte)))))}</p>}
		</Feuille>
	);
}
