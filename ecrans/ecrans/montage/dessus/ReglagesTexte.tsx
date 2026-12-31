// Les réglages d'un texte : ce qui est écrit, et son allure.
import { AlignCenter, AlignLeft, AlignRight } from 'lucide-react';
import { Capsule } from '../../../composants/Capsule.tsx';
import { TEXTE_MONTAGE_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import type { StyleTexte } from '../../../plateforme/contrat/StyleTexte.ts';
import * as T from '../../../textes/montageDessus.ts';
import type { Reglages } from '../reglages/useReglages.ts';
import type { EtatMontage } from '../useMontage.ts';
import { AllureDuTexte } from './AllureDuTexte.tsx';
import { reglerDessus, reglerStyle } from './reglerDessus.ts';
import { SaisieDuTexte } from './SaisieDuTexte.tsx';

const ICONES = { gauche: AlignLeft, centre: AlignCenter, droite: AlignRight };

export function ReglagesTexte({ dessus: { id, contenu }, montage, reglages }: { dessus: Dessus; montage: EtatMontage; reglages: Reglages }) {
	if (contenu.sorte !== 'texte') return null;
	const { style, texte } = contenu;
	const essayer = (change: Partial<StyleTexte>) => reglages.essayer('texte', reglerStyle(id, change));
	const poser = (change: Partial<StyleTexte>) => reglages.faire('texte', reglerStyle(id, change));
	return (
		<>
			<SaisieDuTexte key={id} montage={montage} nom={T.TEXTE} valeur={texte} max={TEXTE_MONTAGE_CARACTERES} geste="texte" videPermis={false}
				calcul={(voulu) => reglerDessus(id, ({ contenu: ici }) => (ici.sorte === 'texte' ? { contenu: { ...ici, texte: voulu } } : {}))} />
			<AllureDuTexte style={style} essayer={essayer} poser={poser}>
				<Capsule nom={T.ALIGNEMENT} choix={(['gauche', 'centre', 'droite'] as const).map((un) => ({ valeur: un, texte: T.ALIGNEMENTS[un], icone: ICONES[un] }))} valeur={style.alignement} quand={(alignement) => poser({ alignement })} pleine />
			</AllureDuTexte>
		</>
	);
}
