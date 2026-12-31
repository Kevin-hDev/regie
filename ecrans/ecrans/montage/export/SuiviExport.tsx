// Un export continue quand on change d'écran ou d'onglet : c'est l'appli qui le mène, pas l'éditeur. Rechargée, elle le reprend.
import { useEffect } from 'react';
import { tourne } from '../../../donnees/relecture.ts';
import type { DuFil, VersLeFil } from '../../../montage/export/travail.ts';
import { PANNE_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import { enErreur, type Plateforme } from '../../../plateforme/plateforme.ts';
import { lireAdressesPolices } from '../usePolices.ts';

/** Le temps, pour un fil qu'on arrête, de rendre l'encodeur et la carte graphique. */
const ARRET_MS = 5000;
/** Rechargée, une page voit ses fils coupés juste avant de partir : dite aussitôt, cette panne arrêterait l'export que la page suivante reprend. */
const PANNE_MS = 1000;

function mener(plateforme: Plateforme): () => void {
	const fils = new Map<Id, Worker>();
	let quitte = false;
	// L'une après l'autre : l'annonce peut arriver pendant que le moteur répond « pas encore » à une première demande.
	let demandes = Promise.resolve();

	const finir = (travail: Id, images: number, panne: string | null) => {
		// Coupée par signe et non par demi-signe : le moteur refuserait la moitié d'un emoji.
		plateforme.agir({ type: 'finir_export', travail, images, panne: panne && [...panne].slice(0, PANNE_CARACTERES).join('') })
			.catch((cause: unknown) => console.warn('Export déjà terminé', enErreur(cause).message));
	};
	const rater = (travail: Id, raison: string) => { setTimeout(finir, PANNE_MS, travail, 0, raison); };
	async function commencer(travail: Id, secours: boolean): Promise<void> {
		if (quitte || fils.has(travail)) return;
		const voulu = await plateforme.agir({ type: 'commencer_export', travail, secours }).catch((cause: unknown) => {
			const { code, message } = enErreur(cause);
			// Pas encore prêt : l'annonce suivra. Déjà terminé : rien à faire.
			if (code !== 'occupe' && code !== 'introuvable') console.warn('Export non commencé', message);
			return null;
		});
		if (voulu === null || quitte) return;
		// Sans elles, un texte sortirait dans une autre police sans que rien ne le dise : l'export s'arrête.
		const polices = await lireAdressesPolices(plateforme).catch((cause: unknown) => { rater(travail, `Polices illisibles : ${enErreur(cause).message}`); return null; });
		if (polices === null || quitte) return;
		const fil = new Worker(new URL('../../../montage/export/travail.ts', import.meta.url), { type: 'module', name: 'montage' });
		fils.set(travail, fil);
		const lacher = () => { fil.terminate(); fils.delete(travail); };
		fil.onmessage = ({ data }: MessageEvent<DuFil>) => {
			if (fils.get(travail) !== fil) return;
			lacher();
			if (data.quoi === 'secours') demander(travail, true);
			else if (data.quoi === 'panne') rater(travail, data.raison);
			else finir(travail, data.images, null);
		};
		fil.onerror = ({ message }) => {
			if (fils.get(travail) !== fil) return;
			lacher();
			rater(travail, `Fil interrompu : ${message}`);
		};
		const medias = Object.fromEntries(Object.entries(voulu.medias).map(([id, adresse]) => [id, plateforme.media(adresse)]));
		fil.postMessage({ quoi: 'commencer', export: voulu, medias, polices, adresse: plateforme.adresseExport(travail), secours } satisfies VersLeFil);
	}
	const demander = (travail: Id, secours: boolean) => { demandes = demandes.then(() => commencer(travail, secours)); };
	const arreter = (travail: Id) => {
		const fil = fils.get(travail);
		if (fil === undefined) return;
		fils.delete(travail);
		fil.postMessage({ quoi: 'arreter' } satisfies VersLeFil);
		setTimeout(() => fil.terminate(), ARRET_MS);
	};

	const taire = plateforme.ecouter((evenement) => {
		if (evenement.type === 'export') demander(evenement.travail, false);
		if (evenement.type === 'travail' && !tourne(evenement.travail)) arreter(evenement.travail.id);
	});
	plateforme.agir({ type: 'travaux' }).then(
		(travaux) => { for (const travail of travaux) if ((travail.genre === 'export' || travail.genre === 'images_montage') && tourne(travail)) demander(travail.id, false); },
		(cause: unknown) => console.warn('Exports en cours inconnus', enErreur(cause).message),
	);
	return () => {
		quitte = true;
		taire();
		for (const fil of fils.values()) fil.terminate();
		fils.clear();
	};
}

export function SuiviExport() {
	const plateforme = usePlateforme();
	useEffect(() => mener(plateforme), [plateforme]);
	return null;
}
