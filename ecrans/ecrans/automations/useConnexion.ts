// Connecter Fewchat : par une fenêtre où l'utilisateur passe par Instagram, ou par le mot de passe. Aucune des deux clés ne reste dans la page.
import { useEffect, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { tourne } from '../../donnees/relecture.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { AutomationsVues } from '../../plateforme/contrat/AutomationsVues.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/automations.ts';

type Etape = 'fenetre' | 'lecture';

export function useConnexion(quandFerme: () => void) {
	const { agir } = useAction();
	const plateforme = usePlateforme();
	const dire = useAvis();
	const travaux = useLecture({ type: 'travaux' }).donnees ?? [];
	// Ceux d'avant la demande : la lecture du jour peut être en route, et elle continue.
	const [connus, setConnus] = useState<string[]>([]);
	const miens = travaux.filter((un) => (un.genre === 'automations' || un.genre === 'connexion_fewchat') && tourne(un) && !connus.includes(un.id));
	const [etape, setEtape] = useState<Etape | null>(null);
	const [erreur, setErreur] = useState<string | null>(null);
	const parti = useRef<Etape | null>(null);
	// Fermée pendant la lecture, la feuille laisse la connexion finir : la suite se dit alors dans un avis.
	const ouverte = useRef(false);
	useEffect(() => { ouverte.current = true; return () => { ouverte.current = false; }; }, []);
	const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const suivre = async (depart: Etape, demander: () => Promise<AutomationsVues | null>) => {
		if (parti.current !== null) return;
		parti.current = depart;
		setConnus(travaux.map(({ id }) => id));
		setEtape(depart);
		setErreur(null);
		try {
			const vues = await demander();
			if (vues === null) return;
			dire(T.connectee(vues.liste.filter(({ origine }) => origine.type === 'fewchat').length));
			if (ouverte.current) quandFerme();
		} catch (cause) {
			if (ouverte.current) setErreur(enErreur(cause).message);
			else if (parti.current !== null && enErreur(cause).code !== 'arrete') signaler(cause);
		} finally {
			parti.current = null;
			setEtape(null);
		}
	};
	return {
		// La fenêtre fermée, la lecture suit dans la même demande.
		etape: etape === 'fenetre' && miens.some(({ genre }) => genre === 'automations') ? 'lecture' as const : etape,
		erreur,
		setErreur,
		parInstagram: (adresse: string) => suivre('fenetre', () => plateforme.connecterInstagram(adresse)),
		parMotDePasse: (adresse: string, secret: string) => suivre('lecture', () => agir({ type: 'connecter_fewchat', adresse, cle: { type: 'mot_de_passe', secret } })),
		renoncer: () => {
			if (parti.current === 'fenetre') void plateforme.fermerConnexion().catch(signaler);
			if (parti.current !== null) for (const { id } of miens) void agir({ type: 'arreter_travail', travail: id }).catch(signaler);
			parti.current = null;
			quandFerme();
		},
	};
}
