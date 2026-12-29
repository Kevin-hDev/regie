// « Recadrer » : l'image entière, et ses quatre bords à tirer pour en enlever. Au clavier, les quatre curseurs du volet font pareil.
import type { CSSProperties } from 'react';
import { bordDuFichier, coins, couperBord, enEntier, etendue, type Bord } from '../../montage/cadrer.ts';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import type { MontageVu } from '../../plateforme/contrat/MontageVu.ts';
import './cadre.css';
import { useCadrageTire } from './useCadrageTire.ts';
import type { EtatMontage } from './useMontage.ts';

const BORDS: Bord[] = ['gauche', 'droite', 'haut', 'bas'];

/** Ce que le lecteur montre pendant ce temps : ce plan en entier, les autres comme ils sont. */
export const planEnEntier = (vu: MontageVu, id: string): MontageVu => ({ ...vu, montage: { ...vu.montage, plans: vu.montage.plans.map((plan) => (plan.id === id ? { ...plan, cadrage: enEntier(plan.cadrage) } : plan)) } });

export function Recadrer({ montage, lecteur, id }: { montage: EtatMontage; lecteur: LecteurMontage; id: string }) {
	const { zone, plan, source, tire, prendre, ecouteurs } = useCadrageTire(montage, lecteur);
	if (plan === null || source === null || (plan.id !== id && !tire)) return null;
	const { cadrage } = plan;
	const { gauche, droite, haut, bas } = etendue(coins(enEntier(cadrage), source, { l: lecteur.format, h: 1 }));
	const enleve = (vu: Bord) => cadrage.coupe[bordDuFichier(vu, cadrage.miroir)];
	const dans = (g: number, h: number, d: number, b: number): CSSProperties => ({ left: `${g * 100}%`, top: `${h * 100}%`, right: `${d * 100}%`, bottom: `${b * 100}%` });
	return (
		<div ref={zone} className="recadrer" style={dans(gauche, haut, 1 - droite, 1 - bas)} {...ecouteurs}>
			<div className="garde" style={dans(enleve('gauche'), enleve('haut'), enleve('droite'), enleve('bas'))}>
				{BORDS.map((vu) => {
					const bord = bordDuFichier(vu, cadrage.miroir);
					const depart = cadrage.coupe[bord];
					return <i key={vu} aria-hidden data-bord={vu} onPointerDown={(evenement) => prendre(evenement, id, ([dx, dy], { width, height }) => ({ coupe }) => ({ coupe: couperBord(coupe, bord, depart + { gauche: dx / width, droite: -dx / width, haut: dy / height, bas: -dy / height }[vu]) }))} />;
				})}
			</div>
		</div>
	);
}
