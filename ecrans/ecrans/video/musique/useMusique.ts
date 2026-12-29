// La musique d'une vidéo à l'écran : ce qui est posé, ce qu'on a en main pendant un geste, et son envoi au lâcher.
import { hashKey, useQueryClient, type QueryClient } from '@tanstack/react-query';
import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { cleDe } from '../../../donnees/cles.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { ChoixMusique } from '../../../plateforme/contrat/ChoixMusique.ts';
import type { ElementVu } from '../../../plateforme/contrat/ElementVu.ts';
import type { GesteMusique } from '../../../plateforme/contrat/GesteMusique.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Musique } from '../../../plateforme/contrat/Musique.ts';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import type { MusiqueVue } from '../../../plateforme/contrat/MusiqueVue.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { ErreurRegie, enErreur } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/musique.ts';
import { sansVides, trouver, type Calcul, type EtatPistes, type Resultat } from '../pistes/montage.ts';
import { envoyer, suivre, voulue, type Geste } from './envois.ts';

/** resultat : ce que calcul a donné, une fois, depuis ces pistes. glisse : tenu à la souris ou au doigt, seul son lâcher le finit. */
type EnMain = { geste: GesteMusique; calcul: Calcul; depuis: Piste[]; resultat: EtatPistes; glisse: boolean };
/** Sans tenir compte de l'ordre des champs : le moteur ne les range pas comme l'écran. */
const memes = (a: unknown, b: unknown) => hashKey([a]) === hashKey([b]);

/** Relit la vidéo, et attend de l'avoir : si la lecture échoue, ce qui est posé reste à l'écran jusqu'à la prochaine réussie. */
async function relire(client: QueryClient, video: Id): Promise<void> {
	const queryKey = cleDe({ type: 'video', video });
	const lues = () => client.getQueryState(queryKey)?.dataUpdateCount;
	const avant = lues();
	await client.refetchQueries({ queryKey, exact: true });
	if (lues() !== avant || avant === undefined) return;
	await new Promise<void>((fini) => {
		const arreter = client.getQueryCache().subscribe(() => { if (lues() !== avant) { arreter(); fini(); } });
	});
}

export function useMusique(recue: VideoDetail, avecBibliotheque: boolean) {
	const video = recue.fiche.id;
	const client = useQueryClient();
	const plateforme = usePlateforme();
	const dire = useAvis();
	const { direAvecAnnuler } = useAnnulation(video);
	// Lue ici plutôt que reçue : quand l'envoi se termine, l'état relu est déjà là, et rien ne revient en arrière une image.
	const detail = useLecture({ type: 'video', video }).donnees ?? recue;
	const bibliotheque = useLecture({ type: 'bibliotheque' }, { actif: avecBibliotheque }).donnees;
	const enRoute = useSyncExternalStore(suivre, () => voulue(video));
	const posee: Musique = enRoute ?? detail.fiche.musique;
	// Ce qui part change la musique : la version finale ne l'a déjà plus.
	const vue: MusiqueVue = enRoute !== null && detail.musique.pose === 'a_jour' ? { ...detail.musique, pose: 'depassee' } : detail.musique;
	const { morceaux: presents } = detail.musique;
	const morceaux = useMemo((): ReadonlyMap<Id, ElementVu> => new Map([...(bibliotheque ?? []), ...presents].map((un) => [un.id, un])), [bibliotheque, presents]);

	const [voulu, setVoulu] = useState<Id | null>(null);
	const [remplace, setRemplace] = useState(false);
	const [enMain, setEnMain] = useState<EnMain | null>(null);
	const main = useRef<EnMain | null>(null);
	const tenir = (tenu: EnMain | null) => { main.current = tenu; setEnMain(tenu); };
	/** Retiré ailleurs pendant qu'on le tenait, un morceau n'a plus rien à régler, et rien ne doit le renvoyer. */
	const encoreLa = (tenu: EnMain | null) => (tenu !== null && trouver(posee.pistes, tenu.resultat.choisi) !== null ? tenu : null);
	const tenu = encoreLa(enMain);
	const pistes = tenu?.resultat.pistes ?? (posee.choix === 'ici' ? posee.pistes : []);
	const choisi = trouver(pistes, voulu) === null ? null : voulu;
	const choisir = (id: Id | null) => { setVoulu(id); setRemplace(false); };
	/** Un pas en arrière : le remplacement d'abord, puis le choix du morceau. */
	const reculer = () => (remplace ? setRemplace(false) : choisir(null));

	const partir = (geste: Geste, dit: string | null, sinon: string) => {
		const lire = async () => (await plateforme.agir({ type: 'video', video })).fiche.musique;
		envoyer(video, geste, posee, { agir: (envoi) => plateforme.agir(envoi), lire, relire: () => relire(client, video) }).then((fait) => {
			// Un « Annuler » d'avant déferait autre chose que ce geste : celui-ci le remplace.
			if (fait !== null && (dit !== null || document.querySelector('.avis .annuler') !== null)) direAvecAnnuler(dit ?? sinon, fait);
		}, (cause: unknown) => dire(`${enErreur(cause).message} ${T.REVENU}`, { erreur: true }));
	};
	/** dit : ce geste s'annonce, avec son bouton « Annuler ». Rend faux si rien ne s'est fait. */
	const faire = (geste: GesteMusique, calcul: Calcul, dit: string | null = null, { depuis, resultat }: { depuis: Piste[]; resultat: Resultat } = { depuis: posee.pistes, resultat: calcul(posee.pistes) }): boolean => {
		tenir(null);
		if (typeof resultat === 'string') { dire(T.EMPECHEMENTS[resultat]); return false; }
		const { pistes: suivantes, choisi: suivant, ailleurs } = sansVides(resultat);
		choisir(suivant);
		if (memes(suivantes, posee.pistes) && posee.choix === 'ici') return false;
		if (ailleurs) dire(T.ailleurs(trouver(suivantes, suivant)!.piste + 1));
		partir((base) => {
			// Rien n'a changé : le résultat déjà à l'écran part, avec les identifiants que ses pistes y portent.
			const refait = memes(base.pistes, depuis) ? resultat : calcul(base.pistes);
			if (typeof refait === 'string') throw new ErreurRegie({ code: 'change_ailleurs', message: T.EMPECHEMENTS[refait], reessayable: false });
			const { pistes: aEnvoyer } = sansVides(refait);
			return { envoi: { type: 'changer_musique', video, pistes: aEnvoyer, geste }, apres: { ...base, choix: 'ici', pistes: aEnvoyer } };
		}, dit, T.GESTES[geste]);
		return true;
	};
	/** dejaDe : les morceaux déjà dans la vidéo, depuis ceux qui y sont notés. */
	const choisirMusique = (choix: ChoixMusique, dejaDe: (notes: Id[]) => Id[] = () => []) => {
		choisir(null);
		if (posee.choix === choix && memes(posee.deja, dejaDe(posee.deja))) return;
		partir((base) => {
			const deja = dejaDe(base.deja);
			return { envoi: { type: 'choisir_musique', video, choix, deja }, apres: { ...base, choix, deja } };
		}, T.CHOIX_NOTE, T.CHOIX_NOTE);
	};
	/** Montre un geste en cours. Au clavier ou sur un curseur, il part quand on lâche. */
	const essayer = (geste: GesteMusique, calcul: Calcul, glisse = false) => {
		const resultat = calcul(posee.pistes);
		if (typeof resultat !== 'string') tenir({ geste, calcul, depuis: posee.pistes, resultat, glisse });
		else if (!glisse) dire(T.EMPECHEMENTS[resultat]);
	};
	const abandonner = () => tenir(null);
	const lacher = () => {
		const fini = encoreLa(main.current);
		if (fini === null) tenir(null);
		else faire(fini.geste, fini.calcul, null, fini);
	};

	const finir = useRef(() => {});
	finir.current = () => { if (main.current !== null && !main.current.glisse) lacher(); };
	useEffect(() => {
		// Une touche tenue change un réglage dix fois : c'est un seul geste, fini quand elle remonte.
		let tenue = false;
		const appui = () => { tenue = true; };
		const souris = () => { tenue = false; };
		const change = () => { if (!tenue) finir.current(); };
		const lache = () => { tenue = false; finir.current(); };
		addEventListener('keydown', appui, true);
		addEventListener('pointerdown', souris, true);
		addEventListener('change', change);
		addEventListener('keyup', lache, true);
		addEventListener('blur', lache);
		return () => {
			removeEventListener('keydown', appui, true);
			removeEventListener('pointerdown', souris, true);
			removeEventListener('change', change);
			removeEventListener('keyup', lache, true);
			removeEventListener('blur', lache);
			finir.current();
		};
	}, []);

	return {
		choix: posee.choix, deja: posee.deja, /** Même celles d'une vidéo dont la musique est ailleurs : elles sont gardées. */ posees: posee.pistes, pistes, morceaux, vue,
		titreDe: (morceau: Id) => morceaux.get(morceau)?.titre ?? T.INTROUVABLE,
		dureeDe: (morceau: Id) => morceaux.get(morceau)?.mesures?.duree_s ?? Infinity,
		choisi, choisir, reculer, remplace: remplace && choisi !== null, setRemplace, enGeste: tenu !== null, enGlisse: tenu?.glisse ?? false, essayer, abandonner, lacher, faire, choisirMusique,
	};
}
export type MusiqueVideo = ReturnType<typeof useMusique>;
