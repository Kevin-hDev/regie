// Les réglages du morceau choisi sur les pistes.
import { Curseur } from '../../../composants/Curseur.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { FONDU_MAX_S, PARTIE_MIN_S, VITESSE_MAX, VITESSE_MIN, VOLUME_MAX_DB, VOLUME_MIN_DB } from '../../../plateforme/contrat/bornes.ts';
import type { GesteMusique } from '../../../plateforme/contrat/GesteMusique.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import * as T from '../../../textes/musique.ts';
import { duree, horloge } from '../../../textes/temps.ts';
import { deplacer, etendueDe, modifier, rogner, trouver, type Cadre, type Calcul } from '../pistes/montage.ts';
import { PAS_DB } from '../pistes/volume.ts';
import { PointsVolume } from './PointsVolume.tsx';
import type { MusiqueVideo } from './useMusique.ts';

const PAS_S = 0.1;
const PAS_VITESSE = 0.01;
/** Un morceau qui commencerait plus près de sa fin ne ferait que se couper. */
const RESTE_MIN_S = 1;
const auDixieme = (valeur: number) => Math.floor(valeur * 10) / 10;
const secondes = (valeur: number) => duree(valeur, { dixieme: true });
const instantDit = (valeur: number) => horloge(valeur, { dixieme: true });

type Props = { musique: MusiqueVideo; cadre: Cadre; instant: () => number };

export function ReglagesPartie({ musique, cadre, instant }: Props) {
	const { posees, essayer, faire } = musique;
	const { partie, piste } = trouver(musique.pistes, musique.choisi)!;
	const { id, volume, fondu_debut_s, fondu_fin_s, vitesse, garder_hauteur, depart_s } = partie;
	const { debut, fin } = etendueDe(partie, cadre);
	const longueur = fin - debut;
	// Jusqu'où le bout de droite peut aller : la fin du son, de la vidéo, ou le morceau d'après.
	const plusLong = trouver(rogner(posees, id, 'fin', Infinity, cadre).pistes, id);
	const longueurMax = plusLong === null ? longueur : etendueDe(plusLong.partie, cadre).fin - debut;
	const dureeMorceau = cadre.dureeDe(partie.morceau);
	const plafond = Math.min(FONDU_MAX_S, auDixieme(longueur));

	const changer = (changement: Partial<Partie>): Calcul => (avant) => modifier(avant, id, changement, cadre);
	const regler = (geste: GesteMusique, changement: Partial<Partie>) => essayer(geste, changer(changement));
	return (
		<div className="reglages-son">
			{typeof volume === 'number' && <Curseur nom={T.VOLUME} valeur={volume} min={VOLUME_MIN_DB} max={VOLUME_MAX_DB} pas={PAS_DB} texte={T.db(volume)} quand={(valeur) => regler('volume', { volume: valeur })} />}
			<PointsVolume volume={volume} debutS={debut} dureeS={longueur} instant={instant} essayer={(valeur) => regler('volume', { volume: valeur })} poser={(valeur) => { faire('volume', changer({ volume: valeur })); }} />
			<Curseur nom={T.FONDU_DEBUT} valeur={fondu_debut_s} min={0} max={plafond} pas={PAS_S} texte={secondes(fondu_debut_s)} quand={(valeur) => regler('fondu', { fondu_debut_s: valeur })} />
			<Curseur nom={T.FONDU_FIN} valeur={fondu_fin_s} min={0} max={plafond} pas={PAS_S} texte={secondes(fondu_fin_s)} quand={(valeur) => regler('fondu', { fondu_fin_s: valeur })} />
			<Curseur nom={T.VITESSE} valeur={vitesse} min={VITESSE_MIN} max={VITESSE_MAX} pas={PAS_VITESSE} texte={T.fois(vitesse)} quand={(valeur) => regler('vitesse', { vitesse: valeur })} />
			<Interrupteur nom={T.HAUTEUR} valeur={garder_hauteur} quand={(valeur) => { faire('hauteur', changer({ garder_hauteur: valeur })); }} />
			<Curseur nom={T.PLACE} valeur={debut} min={0} max={Math.max(0, auDixieme(cadre.dureeS - PARTIE_MIN_S))} pas={PAS_S} texte={instantDit(debut)} quand={(valeur) => essayer('deplacer', (avant) => deplacer(avant, id, valeur, trouver(avant, id)?.piste ?? piste, cadre))} />
			<Curseur nom={T.DUREE} valeur={longueur} min={PARTIE_MIN_S} max={Math.max(PARTIE_MIN_S, longueurMax)} pas={PAS_S} texte={secondes(longueur)} quand={(valeur) => essayer('raccourcir', (avant) => rogner(avant, id, 'fin', debut + valeur, cadre))} />
			<Curseur nom={T.DEPART} valeur={depart_s} min={0} max={Number.isFinite(dureeMorceau) ? Math.max(depart_s, auDixieme(dureeMorceau - RESTE_MIN_S)) : Math.max(depart_s, PAS_S)} pas={PAS_S} texte={instantDit(depart_s)} desactive={!Number.isFinite(dureeMorceau)} quand={(valeur) => regler('raccourcir', { depart_s: valeur })} />
		</div>
	);
}
