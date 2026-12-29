// Le volume, les fondus et la vitesse d'un son : les mêmes curseurs pour un morceau de Musique, un son d'un montage et le son d'un plan.
import { Curseur } from '../../../composants/Curseur.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { FONDU_MAX_S, VITESSE_MAX, VITESSE_MIN, VOLUME_MAX_DB, VOLUME_MIN_DB } from '../../../plateforme/contrat/bornes.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import * as T from '../../../textes/musique.ts';
import { duree } from '../../../textes/temps.ts';
import { PAS_DB } from '../pistes/volume.ts';
import './musique.css';
import { PointsVolume } from './PointsVolume.tsx';

export const PAS_S = 0.1;
const PAS_VITESSE = 0.01;
export const auDixieme = (valeur: number) => Math.floor(valeur * 10) / 10;
export const secondes = (valeur: number) => duree(valeur, { dixieme: true });

type Volume = Pick<Partie, 'volume' | 'fondu_debut_s' | 'fondu_fin_s'>;
type Vitesse = Pick<Partie, 'vitesse' | 'garder_hauteur'>;
type VolumeProps = {
	son: Volume; /** Sa place et sa longueur, en secondes de la vidéo. */ debutS: number; dureeS: number; instant: () => number;
	/** Pendant qu'un curseur bouge. */ essayer: (geste: 'volume' | 'fondu', changement: Partial<Volume>) => void; /** D'un seul coup. */ poser: (geste: 'volume', changement: Partial<Volume>) => void;
};

export function VolumeEtFondus({ son: { volume, fondu_debut_s, fondu_fin_s }, debutS, dureeS, instant, essayer, poser }: VolumeProps) {
	const plafond = Math.min(FONDU_MAX_S, auDixieme(dureeS));
	return (
		<>
			{typeof volume === 'number' && <Curseur nom={T.VOLUME} valeur={volume} min={VOLUME_MIN_DB} max={VOLUME_MAX_DB} pas={PAS_DB} texte={T.db(volume)} quand={(valeur) => essayer('volume', { volume: valeur })} />}
			<PointsVolume volume={volume} debutS={debutS} dureeS={dureeS} instant={instant} essayer={(valeur) => essayer('volume', { volume: valeur })} poser={(valeur) => poser('volume', { volume: valeur })} />
			<Curseur nom={T.FONDU_DEBUT} valeur={fondu_debut_s} min={0} max={plafond} pas={PAS_S} texte={secondes(fondu_debut_s)} quand={(valeur) => essayer('fondu', { fondu_debut_s: valeur })} />
			<Curseur nom={T.FONDU_FIN} valeur={fondu_fin_s} min={0} max={plafond} pas={PAS_S} texte={secondes(fondu_fin_s)} quand={(valeur) => essayer('fondu', { fondu_fin_s: valeur })} />
		</>
	);
}

type VitesseProps = { son: Vitesse; essayer: (geste: 'vitesse', changement: Partial<Vitesse>) => void; poser: (geste: 'hauteur', changement: Partial<Vitesse>) => void };
export function VitesseEtHauteur({ son: { vitesse, garder_hauteur }, essayer, poser }: VitesseProps) {
	return (
		<>
			<Curseur nom={T.VITESSE} valeur={vitesse} min={VITESSE_MIN} max={VITESSE_MAX} pas={PAS_VITESSE} texte={T.fois(vitesse)} quand={(valeur) => essayer('vitesse', { vitesse: valeur })} />
			<Interrupteur nom={T.HAUTEUR} valeur={garder_hauteur} quand={(valeur) => poser('hauteur', { garder_hauteur: valeur })} />
		</>
	);
}
