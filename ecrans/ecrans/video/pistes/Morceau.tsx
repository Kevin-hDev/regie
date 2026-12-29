// Un morceau sur sa piste : son onde, ses fondus, sa ligne de volume, et de quoi l'attraper.
import type { KeyboardEvent, PointerEvent } from 'react';
import { Onde, partDe } from '../../../lecteur/Pistes.tsx';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import { DECODE_MAX_S } from '../../../son/ondes.ts';
import { useOnde } from '../../../son/useOnde.ts';
import { fr } from '../../../textes/francais.ts';
import { INTROUVABLE, SANS_ONDE, TROP_LONG_ICI, etendue } from '../../../textes/musique.ts';
import { horloge } from '../../../textes/temps.ts';
import { Fondus } from './Fondus.tsx';
import { LigneVolume, ampleurDe, type GestesVolume } from './LigneVolume.tsx';
import type { Prise } from './tirer.ts';

type Props = {
	partie: Partie; /** null : il n'est plus dans la bibliothèque. */ titre: string | null; debutS: number; finS: number; /** Ce que la largeur du rail représente. */ dureeS: number;
	/** Infinity : pas encore connue. */ dureeMorceauS: number; adresse: string | null; choisi: boolean; choisir: () => void;
	/** Absent : il se regarde seulement. */ prendre?: (evenement: PointerEvent, prise: Prise) => void; surTouche?: (evenement: KeyboardEvent) => void; /** Absent : sa ligne de volume aussi. */ volume?: GestesVolume;
};

export function Morceau({ partie, titre, debutS, finS, dureeS, dureeMorceauS, adresse, choisi, choisir, prendre, surTouche, volume: gestesVolume }: Props) {
	const { depart_s, vitesse, volume, fondu_debut_s, fondu_fin_s } = partie;
	const { pics, panne, dureeS: dureeLue } = useOnde(adresse, true);
	const longueur = Math.max(0.01, finS - debutS);
	const part = (secondes: number) => (secondes / longueur) * 100;
	const nom = titre ?? INTROUVABLE;
	const souci = Number.isFinite(dureeMorceauS) && dureeMorceauS > DECODE_MAX_S ? TROP_LONG_ICI : SANS_ONDE;
	const poignee = (prise: Prise) => ({ onPointerDown: (evenement: PointerEvent) => { evenement.stopPropagation(); prendre?.(evenement, prise); } });
	return (
		<div className="morceau" data-choisi={choisi || undefined} data-absent={titre === null || undefined} style={{ left: partDe(debutS, dureeS), width: partDe(longueur, dureeS) }}>
			<button type="button" className="morceau-corps" data-partie={partie.id} aria-pressed={choisi} aria-label={fr(etendue(nom, horloge(debutS, { dixieme: true }), horloge(finS, { dixieme: true })))} onClick={choisir} onPointerDown={(evenement) => prendre?.(evenement, 'corps')} onKeyDown={surTouche}>
				{pics && <span className="morceau-onde" style={{ width: `${part((Number.isFinite(dureeMorceauS) ? dureeMorceauS : dureeLue) / vitesse)}%`, left: `${part(-depart_s / vitesse)}%`, transform: `scaleY(${ampleurDe(volume)})` }}><Onde pics={pics} /></span>}
				<Fondus debut={part(fondu_debut_s)} fin={part(fondu_fin_s)} />
				<span className="morceau-nom coupe" aria-hidden>{fr(panne ? `${nom} (${souci.toLowerCase()})` : nom)}</span>
			</button>
			{choisi && prendre && (
				<>
					<span className="bout" data-bout="debut" aria-hidden {...poignee('debut')} />
					<span className="bout" data-bout="fin" aria-hidden {...poignee('fin')} />
					<span className="coin" data-coin="debut" aria-hidden style={{ left: `${Math.min(100, part(fondu_debut_s))}%` }} {...poignee('fonduDebut')}><i /></span>
					<span className="coin" data-coin="fin" aria-hidden style={{ right: `${Math.min(100, part(fondu_fin_s))}%` }} {...poignee('fonduFin')}><i /></span>
				</>
			)}
			{/* Après les poignées : le premier point, posé sur le bord, reste attrapable. */}
			{typeof volume !== 'number' && <LigneVolume points={volume} debutS={debutS} dureeS={longueur} gestes={choisi ? gestesVolume : undefined} />}
		</div>
	);
}
