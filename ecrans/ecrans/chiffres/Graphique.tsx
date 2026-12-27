// Une mesure, un réseau, une période : un point par sortie. Le tableau au-dessous dit tout ce que montre le graphique.
import { lieu } from '../../langue/dire.ts';
import { useCallback, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react';
import { aller, lienVideo } from '../../coquille/route.ts';
import { useZoom } from '../../coquille/zoom.ts';
import { virgules } from '../../langue/ponctuation.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import * as T from '../../textes/chiffres.ts';
import { fr, RESEAUX } from '../../textes/francais.ts';
import { jour, jourHeure } from '../../textes/temps.ts';
import { echelleDe } from './echelle.ts';
import type { Ligne } from './lignes.ts';

type Props = { reseau: Reseau; mesure: T.Mesure; /** Les sorties de ce réseau sur la période. */ lignes: Ligne[]; depuis: number; jusque: number };

// En pixels à 100 % : le texte suit le zoom de l'appli, ses marges aussi.
const DESSIN = { HAUTEUR: 180, HAUT: 14, BAS: 24, COLONNE: 8, DATE: 80, PIED: 6 };
const DATES = 5;

export function Graphique({ reseau, mesure, lignes, depuis, jusque }: Props) {
	const cadre = useRef<HTMLDivElement>(null);
	const [largeur, setLargeur] = useState(0);
	const [rang, setRang] = useState<number | null>(null);
	// Le cadre n'existe que s'il y a des points : on le mesure quand il arrive.
	const mesurer = useCallback((element: HTMLDivElement) => {
		cadre.current = element;
		const veille = new ResizeObserver(([{ contentRect }]) => setLargeur(contentRect.width));
		veille.observe(element);
		return () => { veille.disconnect(); cadre.current = null; };
	}, []);

	const zoom = useZoom();
	const [HAUTEUR, HAUT, BAS, COLONNE, DATE, PIED] = Object.values(DESSIN).map((taille) => taille * zoom);
	const points = lignes.filter((ligne) => ligne[mesure] !== null).sort((a, b) => Date.parse(a.le) - Date.parse(b.le));
	const echelle = echelleDe(points.map((ligne) => ligne[mesure]!), { entier: mesure !== 'temps_moyen_s' && mesure !== 'partis_avant_3_s', permisParDix: mesure === 'vues' });
	const libelles = echelle.graduations.map((valeur) => valeur.toLocaleString(lieu()));
	const gauche = Math.max(...libelles.map(({ length }) => length)) * COLONNE + COLONNE;
	const [dedans, bas] = [Math.max(1, largeur - gauche - COLONNE), HAUTEUR - BAS];
	const x = (le: string | number) => gauche + ((new Date(le).getTime() - depuis) / (jusque - depuis)) * dedans;
	const y = (valeur: number) => bas - echelle.place(valeur) * (bas - HAUT);
	const nombreDates = Math.max(2, Math.min(DATES, Math.floor(dedans / DATE)));
	const dates = Array.from({ length: nombreDates }, (_, numero) => depuis + ((jusque - depuis) * numero) / (nombreDates - 1));
	const choisi = rang === null ? null : points[rang] ?? null;
	const dit = choisi && T.phrase(mesure, choisi[mesure]!);
	const ouvrir = () => { if (choisi) aller(lienVideo(choisi.video, 'sorties')); };

	const viser = (evenement: PointerEvent) => {
		const { left, top } = cadre.current!.getBoundingClientRect();
		const [px, py] = [evenement.clientX - left, evenement.clientY - top];
		let proche: number | null = null;
		let moindre = Infinity;
		points.forEach((ligne, numero) => { const loin = Math.hypot(x(ligne.le) - px, (y(ligne[mesure]!) - py) / 2); if (loin < moindre) { moindre = loin; proche = numero; } });
		setRang(proche);
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const suivant = { ArrowLeft: (rang ?? points.length) - 1, ArrowRight: (rang ?? -1) + 1, Home: 0, End: points.length - 1 }[evenement.key];
		if (suivant !== undefined) { evenement.preventDefault(); setRang(Math.max(0, Math.min(points.length - 1, suivant))); }
		if (evenement.key === 'Enter') ouvrir();
		if (evenement.key === 'Escape') setRang(null);
	};

	return (
		<figure className="graphique">
			<figcaption><b>{fr(T.legende(mesure, RESEAUX[reseau]))}</b> <span className="discret">{fr(T.mesurees(points.length, lignes.length, jour(depuis), jour(jusque)))}</span></figcaption>
			{echelle.parDix && <p className="discret petit">{fr(T.ECHELLE_PAR_DIX)}</p>}
			{points.length === 0 ? <p className="discret rien" style={{ minHeight: HAUTEUR }}>{fr(T.RIEN_DE_NOTE)}</p> : (
				<div ref={mesurer} className="toile" role="group" aria-label={fr(T.aideGraphique(mesure, RESEAUX[reseau]))} tabIndex={0} onKeyDown={surTouche} onPointerMove={viser} onPointerDown={viser} onPointerLeave={() => setRang(null)} onBlur={() => setRang(null)} onClick={ouvrir} style={{ minHeight: HAUTEUR, cursor: choisi ? 'pointer' : undefined }}>
					{largeur > 0 && (
						<svg width={largeur} height={HAUTEUR} aria-hidden>
							{echelle.graduations.map((valeur, numero) => <g key={valeur}><line className="trait" x1={gauche} x2={largeur - COLONNE} y1={y(valeur)} y2={y(valeur)} /><text x={gauche - COLONNE} y={y(valeur)} dominantBaseline="middle" textAnchor="end">{libelles[numero]}</text></g>)}
							{dates.map((date, numero) => <text key={date} x={x(date)} y={HAUTEUR - PIED} textAnchor={numero === 0 ? 'start' : numero === dates.length - 1 ? 'end' : 'middle'}>{jour(date)}</text>)}
							{choisi && <line className="repere" x1={x(choisi.le)} x2={x(choisi.le)} y1={HAUT} y2={bas} />}
							{points.map((ligne, numero) => <circle key={ligne.cle} className="point" cx={x(ligne.le)} cy={y(ligne[mesure]!)} r={numero === rang ? 6 : 4.5} />)}
						</svg>
					)}
					{choisi && (
						<div className="lecture-point" data-gauche={x(choisi.le) > largeur / 2 || undefined} style={{ left: x(choisi.le) }}>
							<b>{dit}</b><span className="coupe">{fr(choisi.titre)}</span><span className="discret">{jourHeure(choisi.le)}</span>
						</div>
					)}
				</div>
			)}
			<p className="lu-seulement" aria-live="polite">{choisi && virgules([dit, fr(choisi.titre), jourHeure(choisi.le)])}</p>
		</figure>
	);
}
