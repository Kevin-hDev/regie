// La musique d'une vidéo à l'écran : ce qui est posé, ce qu'on a en main pendant un geste, et son envoi au lâcher.
import { useQueryClient, type QueryClient } from '@tanstack/react-query';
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
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/musique.ts';
import { sansVides, trouver, type Montage, type Resultat } from '../pistes/montage.ts';
import { envoyer, suivre, voulue, type EnvoiMusique } from './envois.ts';

/** glisse : tenu à la souris ou au doigt, seul son lâcher le finit. */
type EnMain = { geste: GesteMusique; resultat: Montage; glisse: boolean };
const memes = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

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
	const { direAvecAnnuler } = useAnnulation();
	// Lue ici plutôt que reçue : quand l'envoi se termine, l'état relu est déjà là, et rien ne revient en arrière une image.
	const detail = useLecture({ type: 'video', video }).donnees ?? recue;
	const bibliotheque = useLecture({ type: 'bibliotheque' }, { actif: avecBibliotheque }).donnees;
	const posee: Musique = useSyncExternalStore(suivre, () => voulue(video)) ?? detail.fiche.musique;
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

	const partir = (envoi: EnvoiMusique, apres: Musique, dit: string | null, sinon: string) => {
		envoyer(envoi, apres, { agir: (un) => plateforme.agir(un), relire: () => relire(client, video) }).then((fait) => {
			// Un « Annuler » d'avant déferait autre chose que ce geste : celui-ci le remplace.
			if (fait !== null && (dit !== null || document.querySelector('.avis .annuler') !== null)) direAvecAnnuler(dit ?? sinon, fait);
		}, (cause: unknown) => dire(`${enErreur(cause).message} ${T.REVENU}`, { erreur: true }));
	};
	/** dit : ce geste s'annonce, avec son bouton « Annuler ». Rend faux si rien ne s'est fait. */
	const faire = (geste: GesteMusique, resultat: Resultat, dit: string | null = null): boolean => {
		tenir(null);
		if (typeof resultat === 'string') { dire(T.EMPECHEMENTS[resultat]); return false; }
		const { pistes: suivantes, choisi: suivant, ailleurs } = sansVides(resultat);
		choisir(suivant);
		if (memes(suivantes, posee.pistes) && posee.choix === 'ici') return false;
		if (ailleurs) dire(T.ailleurs(trouver(suivantes, suivant)!.piste + 1));
		partir({ type: 'changer_musique', video, pistes: suivantes, geste }, { ...posee, choix: 'ici', pistes: suivantes }, dit, T.GESTES[geste]);
		return true;
	};
	const choisirMusique = (choix: ChoixMusique, deja: Id[] = []) => {
		choisir(null);
		if (posee.choix !== choix || !memes(posee.deja, deja)) partir({ type: 'choisir_musique', video, choix, deja }, { ...posee, choix, deja }, T.CHOIX_NOTE, T.CHOIX_NOTE);
	};
	/** Montre un geste en cours. Au clavier ou sur un curseur, il part quand on lâche. */
	const essayer = (geste: GesteMusique, resultat: Resultat, glisse = false) => {
		if (typeof resultat !== 'string') tenir({ geste, resultat, glisse });
		else if (!glisse) dire(T.EMPECHEMENTS[resultat]);
	};
	const abandonner = () => tenir(null);
	const lacher = () => {
		const fini = encoreLa(main.current);
		if (fini === null) tenir(null);
		else faire(fini.geste, fini.resultat);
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
		choix: posee.choix, deja: posee.deja, /** Même celles d'une vidéo dont la musique est ailleurs : elles sont gardées. */ posees: posee.pistes, pistes, morceaux, vue: detail.musique,
		titreDe: (morceau: Id) => morceaux.get(morceau)?.titre ?? T.INTROUVABLE,
		dureeDe: (morceau: Id) => morceaux.get(morceau)?.mesures?.duree_s ?? Infinity,
		choisi, choisir, reculer, remplace: remplace && choisi !== null, setRemplace, enGlisse: tenu?.glisse ?? false, essayer, abandonner, lacher, faire, choisirMusique,
	};
}
export type MusiqueVideo = ReturnType<typeof useMusique>;
