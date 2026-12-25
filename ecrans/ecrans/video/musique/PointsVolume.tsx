// Le volume moment par moment : la liste des points, en plus de leur place sur la piste.
import { Plus, X } from 'lucide-react';
import type { MouseEvent } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton, BoutonIcone } from '../../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../../composants/clavier.ts';
import { Curseur } from '../../../composants/Curseur.tsx';
import { POINTS_VOLUME_MAX, VOLUME_MAX_DB, VOLUME_MIN_DB } from '../../../plateforme/contrat/bornes.ts';
import type { Volume } from '../../../plateforme/contrat/Volume.ts';
import * as T from '../../../textes/musique.ts';
import { horloge } from '../../../textes/temps.ts';
import { PAS_DB, ajouterPoint, deplacerPoint, retirerPoint } from '../pistes/volume.ts';

type Props = {
	volume: Volume; /** La place et la longueur du morceau, en secondes de la vidéo ; les points se comptent depuis debutS. */ debutS: number; dureeS: number; instant: () => number;
	/** Pendant qu'un curseur bouge. */ essayer: (volume: Volume) => void; /** D'un seul coup. */ poser: (volume: Volume) => void;
};

export function PointsVolume({ volume, debutS, dureeS, instant, essayer, poser }: Props) {
	const dire = useAvis();
	const points = typeof volume === 'number' ? null : volume;
	const ajouter = () => {
		const t = instant() - debutS;
		if (t < 0 || t > dureeS) return dire(T.EMPECHEMENTS.hors_du_morceau);
		const ajoute = ajouterPoint(volume, t, dureeS);
		if (ajoute === null) return dire(points && points.length >= POINTS_VOLUME_MAX ? T.TROP_DE_POINTS : T.POINT_DEJA_LA);
		poser(ajoute.volume);
	};
	const retirer = ({ currentTarget }: MouseEvent, rang: number) => {
		const ligne = currentTarget.closest('.point-ligne')!;
		const suivre = garderClavier(ligne, [...chezLesVoisines(ligne, '.rond'), ligne.parentElement!.querySelector<HTMLElement>('.ajouter-point')]);
		poser(retirerPoint(points!, rang));
		requestAnimationFrame(suivre);
	};
	const rendreConstant = ({ currentTarget }: MouseEvent) => {
		const suivre = garderClavier(currentTarget, [currentTarget.parentElement!.querySelector<HTMLElement>('.ajouter-point')]);
		poser(points![0].db);
		requestAnimationFrame(suivre);
	};
	const a = (t: number) => horloge(debutS + t, { dixieme: true });
	return (
		<div className="points-volume">
			{points?.map(({ t, db: niveau }, rang) => (
				<div key={t} className="point-ligne">
					<Curseur nom={T.pointA(a(t))} valeur={niveau} min={VOLUME_MIN_DB} max={VOLUME_MAX_DB} pas={PAS_DB} texte={T.db(niveau)} quand={(valeur) => essayer(deplacerPoint(points, rang, t, valeur, dureeS))} />
					<BoutonIcone icone={X} nom={T.retirerPointA(a(t))} onClick={(evenement) => retirer(evenement, rang)} />
				</div>
			))}
			<Bouton className="ajouter-point" icone={Plus} genre="lien" onClick={ajouter}>{T.POINT}</Bouton>
			{points && <Bouton genre="lien" onClick={rendreConstant}>{T.VOLUME_CONSTANT}</Bouton>}
		</div>
	);
}
