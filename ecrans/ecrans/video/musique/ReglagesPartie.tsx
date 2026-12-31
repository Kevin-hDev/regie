// Les réglages du morceau choisi sur les pistes.
import { Curseur } from '../../../composants/Curseur.tsx';
import { PARTIE_MIN_S } from '../../../plateforme/contrat/bornes.ts';
import type { GesteMusique } from '../../../plateforme/contrat/GesteMusique.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import * as T from '../../../textes/musique.ts';
import { horloge } from '../../../textes/temps.ts';
import { deplacer, etendueDe, modifier, rogner, trouver, type Cadre, type Calcul } from '../pistes/montage.ts';
import { PAS_S, VitesseEtHauteur, VolumeEtFondus, auDixieme, secondes } from './CurseursSon.tsx';
import type { MusiqueVideo } from './useMusique.ts';

/** Un morceau qui commencerait plus près de sa fin ne ferait que se couper. */
const RESTE_MIN_S = 1;
const instantDit = (valeur: number) => horloge(valeur, { dixieme: true });

type Props = { musique: MusiqueVideo; cadre: Cadre; instant: () => number };

export function ReglagesPartie({ musique, cadre, instant }: Props) {
	const { posees, essayer, faire } = musique;
	const { partie, piste } = trouver(musique.pistes, musique.choisi)!;
	const { id, depart_s } = partie;
	const { debut, fin } = etendueDe(partie, cadre);
	const longueur = fin - debut;
	// Jusqu'où le bout de droite peut aller : la fin du son, de la vidéo, ou le morceau d'après.
	const plusLong = trouver(rogner(posees, id, 'fin', Infinity, cadre).pistes, id);
	const longueurMax = plusLong === null ? longueur : etendueDe(plusLong.partie, cadre).fin - debut;
	const dureeMorceau = cadre.dureeDe(partie.morceau);

	const changer = (changement: Partial<Partie>): Calcul => (avant) => modifier(avant, id, changement, cadre);
	const regler = (geste: GesteMusique, changement: Partial<Partie>) => essayer(geste, changer(changement));
	const poser = (geste: GesteMusique, changement: Partial<Partie>) => { faire(geste, changer(changement)); };
	return (
		<div className="reglages-son">
			<VolumeEtFondus son={partie} debutS={debut} dureeS={longueur} instant={instant} essayer={regler} poser={poser} />
			<VitesseEtHauteur son={partie} essayer={regler} poser={poser} />
			<Curseur nom={T.PLACE} valeur={debut} min={0} max={Math.max(0, auDixieme(cadre.dureeS - PARTIE_MIN_S))} pas={PAS_S} texte={instantDit(debut)} quand={(valeur) => essayer('deplacer', (avant) => deplacer(avant, id, valeur, trouver(avant, id)?.piste ?? piste, cadre))} />
			<Curseur nom={T.DUREE} valeur={longueur} min={PARTIE_MIN_S} max={Math.max(PARTIE_MIN_S, longueurMax)} pas={PAS_S} texte={secondes(longueur)} quand={(valeur) => essayer('raccourcir', (avant) => rogner(avant, id, 'fin', debut + valeur, cadre))} />
			<Curseur nom={T.DEPART} valeur={depart_s} min={0} max={Number.isFinite(dureeMorceau) ? Math.max(depart_s, auDixieme(dureeMorceau - RESTE_MIN_S)) : Math.max(depart_s, PAS_S)} pas={PAS_S} texte={instantDit(depart_s)} desactive={!Number.isFinite(dureeMorceau)} quand={(valeur) => regler('raccourcir', { depart_s: valeur })} />
		</div>
	);
}
