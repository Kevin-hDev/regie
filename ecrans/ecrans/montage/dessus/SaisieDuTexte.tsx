// Un texte qui se tape : montré sur l'image à chaque lettre, envoyé une fois, en quittant la saisie. Échap rend celui d'avant.
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { Champ } from '../../../composants/Champ.tsx';
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { GesteMontage } from '../../../plateforme/contrat/GesteMontage.ts';
import type { Calcul } from '../reglages/regler.ts';
import type { EtatMontage } from '../useMontage.ts';

/** Met le clavier dans la saisie du texte choisi, tout le texte pris. Après le dessin du volet, qui peut encore arriver. */
export function aEcrire(): void {
	requestAnimationFrame(() => {
		const saisie = document.querySelector<HTMLTextAreaElement>('.saisie-texte textarea');
		saisie?.focus();
		saisie?.select();
	});
}

type Props = {
	montage: EtatMontage; nom: string; valeur: string; max: number; geste: GesteMontage; calcul: (texte: string) => Calcul;
	/** Faux : vide, on garde le texte d'avant au lieu de l'envoyer. */ videPermis: boolean; aide?: string;
};

export function SaisieDuTexte({ montage, nom, valeur, max, geste, calcul, videPermis, aide }: Props) {
	const [brouillon, noter] = useState<string | null>(null);
	const tape = useRef<string | null>(null);
	const fige = montage.vu.lecture_seule;
	const changements = (texte: string, ecrit = montage.actuel().montage): ChangementMontage[] => (!videPermis && texte.trim() === '' ? [] : calcul(texte)(ecrit) as ChangementMontage[]);
	const finir = () => {
		const texte = tape.current;
		tape.current = null;
		noter(null);
		if (texte === null) return;
		const voulus = changements(texte);
		if (voulus.length === 0) montage.abandonner();
		else montage.faire(geste, voulus);
	};
	// Choisir autre chose démonte la saisie sans qu'elle perde le clavier : ce qui est tapé part quand même.
	const dernier = useRef(finir);
	dernier.current = finir;
	useEffect(() => () => dernier.current(), []);
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.key !== 'Escape' || tape.current === null) return;
		evenement.preventDefault();
		evenement.stopPropagation();
		tape.current = null;
		noter(null);
		montage.abandonner();
	};
	return (
		<div className="saisie-texte">
			<Champ nom={nom} valeur={brouillon ?? valeur} lignes={3} max={max} fige={fige} aide={aide} auClavier={surTouche} quandQuitte={finir}
				quand={(texte) => { tape.current = texte; noter(texte); montage.essayer(changements(texte, montage.base.montage)); }} />
		</div>
	);
}
