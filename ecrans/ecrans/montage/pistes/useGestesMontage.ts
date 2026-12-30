// Les gestes de la barre, du menu et du clavier : chacun part du montage du moment et de l'image qu'on voit.
import { useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { imageVue, instantDe } from '../../../montage/temps.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { COPIER } from '../../../textes/composants.ts';
import * as M from '../../../textes/musique.ts';
import { COLLER, DEPLACER, DETACHER, EMPORTER, ENLEVER_APRES, ENLEVER_AVANT, RAISONS } from '../../../textes/pistesMontage.ts';
import { detacher } from '../menuPlan.ts';
import type { EtatMontage } from '../useMontage.ts';
import { cibleDe, cibles, couperGroupe, couperIci, couperPartout, deplacer, dupliquer, enlever, supprimer } from './gestes.ts';
import { coller, copier, dupliquerGroupe, supprimerGroupe, type Copie, type RaisonGroupe, type VouluGroupe } from './gestesGroupe.ts';
import { pasDuGroupe } from './glisserGroupe.ts';
import { nommerPistes } from './groupe.ts';

/** Ce qu'on a copié. Une seule copie, gardée tant que l'appli est ouverte : on peut passer par un autre écran avant de coller. */
let copie: Copie | null = null;

/** `montrer` amène cet instant sous les yeux. */
export function useGestesMontage(montage: EtatMontage, lecteur: Lecteur, montrer: (t: number) => void) {
	const dire = useAvis();
	const { aimant, choisi, choisir, choisis } = montage;
	const plusieurs = choisis.size > 1;
	const noms = useRef(nommerPistes());
	const refuser = (nom: string, raison: RaisonGroupe | 'lecture_seule') => dire(M.impossible(nom, RAISONS[raison]), { erreur: true });
	const jouer = (nom: string, calcul: (ecrit: Montage, t: number) => VouluGroupe | RaisonGroupe) => {
		const { montage: ecrit, lecture_seule } = montage.actuel();
		if (lecture_seule) return refuser(nom, 'lecture_seule');
		const { images_par_s: ips } = ecrit.format;
		const voulu = calcul(ecrit, instantDe(imageVue(lecteur.instant(), ips), ips));
		if (typeof voulu === 'string') return refuser(nom, voulu);
		if (!montage.faire(voulu.geste, voulu.changements, voulu.medias)) return;
		choisir(voulu.choisi);
		if (voulu.instantS !== undefined) lecteur.aller(voulu.instantS);
	};
	/** Un pas du clavier : il se montre, et partira quand on lâchera la touche. Rend false s'il ne se peut pas. */
	const unPas = (images: number, pistes: number): boolean => {
		const { base: { montage: base, lecture_seule }, vu } = montage;
		// Tant que la touche est tenue, une piste neuve garde son nom : sinon elle se referait à chaque pas.
		if (!montage.tenu) noms.current = nommerPistes();
		const voulu = lecture_seule ? 'lecture_seule' : plusieurs ? pasDuGroupe(base, vu.montage, aimant, choisis, images, noms.current) : deplacer(base, vu.montage, choisi, images, pistes);
		if (typeof voulu === 'string') { refuser(DEPLACER, voulu); return false; }
		montage.essayer(voulu.changements);
		const apres = appliquer(base, aimant, voulu.changements);
		const ici = typeof apres === 'string' ? null : plusieurs ? cibles(apres).find(({ id }) => choisis.has(id)) : cibleDe(apres, choisi);
		if (ici != null) montrer(ici.debutS);
		return true;
	};
	const garder = (nom: string): boolean => {
		const voulue = copier(montage.actuel().montage, choisis);
		if (typeof voulue === 'string') { refuser(nom, voulue); return false; }
		copie = voulue;
		return true;
	};
	/** `id` : un élément désigné, choisi ou non. Sans lui, tout ce qui est choisi. */
	const retirer = (id: Id | null = null) => jouer(M.SUPPRIMER, (ecrit) => (id === null && plusieurs ? supprimerGroupe(ecrit, choisis) : supprimer(ecrit, id ?? choisi)));
	const raccourcir = (nom: string, cote: 'avant' | 'apres') => jouer(nom, (ecrit, t) => {
		const voulu = enlever(ecrit, choisi, t, cote);
		return plusieurs && typeof voulu !== 'string' ? { ...voulu, choisi: [...choisis] } : voulu;
	});
	return {
		deplacer: unPas,
		couper: () => jouer(M.COUPER, (ecrit, t) => (plusieurs ? couperGroupe(ecrit, choisis, t) : couperIci(ecrit, choisi, t))),
		couperPartout: () => jouer(M.COUPER, (ecrit, t) => couperPartout(ecrit, t)),
		enleverAvant: () => raccourcir(ENLEVER_AVANT, 'avant'),
		enleverApres: () => raccourcir(ENLEVER_APRES, 'apres'),
		dupliquer: (id: Id | null = null) => jouer(M.DUPLIQUER, (ecrit, t) => (id === null && plusieurs ? dupliquerGroupe(ecrit, aimant, choisis) : dupliquer(ecrit, id ?? choisi, t))),
		supprimer: retirer,
		copier: () => { garder(COPIER); },
		/** Le retire, et le garde pour le coller. */
		emporter: () => { if (montage.actuel().lecture_seule) refuser(EMPORTER, 'lecture_seule'); else if (garder(EMPORTER)) retirer(); },
		coller: () => jouer(COLLER, (ecrit, t) => (copie === null ? 'rien_copie' : coller(ecrit, aimant, copie, t))),
		toutChoisir: () => choisir([...new Set(cibles(montage.vu.montage).map(({ id }) => id))]),
		/** Sans son, ou déjà détaché, il n'y a rien à faire ni à dire. */
		detacher: (id: Id) => jouer(DETACHER, (ecrit) => { const voulu = detacher(ecrit, id); return voulu === 'sans_son' || voulu === 'deja_muet' ? { geste: 'detacher', changements: [], choisi: id } : voulu; }),
	};
}
export type Gestes = ReturnType<typeof useGestesMontage>;
