// Les gestes de la barre, du menu et du clavier : chacun part du montage du moment et de l'image qu'on voit.
import { useAvis } from '../../../composants/Avis.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { appliquer } from '../../../montage/appliquer.ts';
import { imageVue, instantDe } from '../../../montage/temps.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import * as M from '../../../textes/musique.ts';
import { DEPLACER, DETACHER, ENLEVER_APRES, ENLEVER_AVANT, RAISONS } from '../../../textes/pistesMontage.ts';
import { detacher } from '../menuPlan.ts';
import type { EtatMontage } from '../useMontage.ts';
import { cibleDe, couperIci, couperPartout, deplacer, dupliquer, enlever, supprimer, type Raison, type Voulu } from './gestes.ts';

/** `montrer` amène cet instant sous les yeux. */
export function useGestesMontage(montage: EtatMontage, lecteur: Lecteur, montrer: (t: number) => void) {
	const dire = useAvis();
	const { choisi, choisir } = montage;
	const refuser = (nom: string, raison: Raison | 'lecture_seule') => dire(M.impossible(nom, RAISONS[raison]), { erreur: true });
	const jouer = (nom: string, calcul: (ecrit: Montage, t: number) => Voulu | Raison) => {
		const { montage: ecrit, lecture_seule } = montage.actuel();
		if (lecture_seule) return refuser(nom, 'lecture_seule');
		const { images_par_s: ips } = ecrit.format;
		const voulu = calcul(ecrit, instantDe(imageVue(lecteur.instant(), ips), ips));
		if (typeof voulu === 'string') return refuser(nom, voulu);
		montage.faire(voulu.geste, voulu.changements);
		choisir(voulu.choisi);
		if (voulu.instantS !== undefined) lecteur.aller(voulu.instantS);
	};
	/** Un pas du clavier : il se montre, et partira quand on lâchera la touche. Rend false s'il ne se peut pas. */
	const unPas = (images: number, pistes: number): boolean => {
		const { base: { montage: base, lecture_seule }, vu, aimant } = montage;
		const voulu = lecture_seule ? 'lecture_seule' : deplacer(base, vu.montage, choisi, images, pistes);
		if (typeof voulu === 'string') { refuser(DEPLACER, voulu); return false; }
		montage.essayer(voulu.changements);
		const apres = appliquer(base, aimant, voulu.changements);
		const ici = typeof apres === 'string' ? null : cibleDe(apres, choisi);
		if (ici !== null) montrer(ici.debutS);
		return true;
	};
	return {
		deplacer: unPas,
		couper: () => jouer(M.COUPER, (ecrit, t) => couperIci(ecrit, choisi, t)),
		couperPartout: () => jouer(M.COUPER, couperPartout),
		enleverAvant: () => jouer(ENLEVER_AVANT, (ecrit, t) => enlever(ecrit, choisi, t, 'avant')),
		enleverApres: () => jouer(ENLEVER_APRES, (ecrit, t) => enlever(ecrit, choisi, t, 'apres')),
		dupliquer: (id = choisi) => jouer(M.DUPLIQUER, (ecrit, t) => dupliquer(ecrit, id, t)),
		supprimer: (id = choisi) => jouer(M.SUPPRIMER, (ecrit) => supprimer(ecrit, id)),
		/** Le menu ne le propose que s'il y a un son à détacher ; s'il vient de partir, il n'y a plus rien à faire. */
		detacher: (id: Id) => jouer(DETACHER, (ecrit) => { const voulu = detacher(ecrit, id); return typeof voulu === 'string' ? { geste: 'detacher', changements: [], choisi: id } : voulu; }),
	};
}
export type Gestes = ReturnType<typeof useGestesMontage>;
