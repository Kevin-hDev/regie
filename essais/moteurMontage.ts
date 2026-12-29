// Un moteur de montage joué : il applique ce qu'on lui envoie, compte ses révisions et refuse celles d'avant, comme le vrai.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { appliquer } from '../ecrans/montage/appliquer.ts';
import { montageVu, ouvert, ouvrirMontage } from './editeurDonnees.ts';

type Geste = Extract<Action, { type: 'changer_montage' }>;
type Passe = { action: string; avant: Montage; apres: Montage; annulee: boolean };

export async function ouvrirVivant(page: Page, depart: MontageVu = montageVu(), reponses: Parameters<typeof ouvrirMontage>[2] = {}) {
	const etat = { vu: depart, lectures: 0 };
	const gestes: Geste[] = [];
	const passe: Passe[] = [];
	const poser = (montage: Montage) => { etat.vu = { ...etat.vu, montage: { ...montage, revision: etat.vu.montage.revision + 1 } }; };
	const revenir = (action: string, annulee: boolean) => {
		const une = passe.find((geste) => geste.action === action)!;
		une.annulee = annulee;
		poser(annulee ? une.avant : une.apres);
		void joue.annoncer({ type: 'videos', videos: ['v1'] });
		return { action, quoi: 'Montage' };
	};
	const joue = await ouvrirMontage(page, () => { etat.lectures += 1; return ouvert(etat.vu); }, {
		changer_montage: ({ aimant, changements }: Geste) => {
			const avant = etat.vu.montage;
			const apres = appliquer(avant, aimant, changements);
			if (typeof apres === 'string') throw new Error(`Le moteur joué refuse : ${apres}`);
			poser(apres);
			passe.push({ action: `a${passe.length + 1}`, avant, apres, annulee: false });
			return { action: passe.at(-1)!.action, revision: etat.vu.montage.revision, modifie_le: '2026-03-04T10:21:00Z' };
		},
		historique: () => passe.toReversed().map(({ action, annulee }) => ({ id: action, quoi: 'Montage', par: 'utilisateur', le: '2026-03-04T10:21:00Z', video: 'v1', annulee, annulable: true })),
		annuler: ({ action }: { action: string }) => revenir(action, true),
		retablir: ({ action }: { action: string }) => revenir(action, false),
		...reponses,
	});
	await page.route('**/agir', (route) => {
		const action = route.request().postDataJSON() as Action;
		if (action.type !== 'changer_montage') return route.fallback();
		gestes.push(action);
		if (action.revision === etat.vu.montage.revision) return route.fallback();
		return route.fulfill({ status: 400, json: { code: 'change_ailleurs', message: 'ailleurs', reessayable: false } });
	});
	const relire = () => joue.annoncer({ type: 'videos', videos: ['v1'] });
	return {
		...joue, etat, gestes, relire,
		/** Une IA change le montage pendant que l'écran est ouvert. */
		ailleurs: async (changer: (montage: Montage) => Montage, { annoncer = true } = {}) => { poser(changer(etat.vu.montage)); if (annoncer) await relire(); },
	};
}
export type Vivant = Awaited<ReturnType<typeof ouvrirVivant>>;
