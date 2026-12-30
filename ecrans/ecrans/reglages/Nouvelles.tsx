// Où naissent les nouvelles vidéos d'un dossier (ou celles sans projet), et de quoi le changer.
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { useRelais } from '../../composants/clavier.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useRef } from 'react';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { OuNaissent } from '../../plateforme/contrat/OuNaissent.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/reglages.ts';

/** `source` null : les vidéos sans projet. */
export function Nouvelles({ source, nom, naissent: { montre, choisi } }: { source: Id | null; nom: string | null; naissent: OuNaissent }) {
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const zone = useRef<HTMLDivElement>(null);
	// « Remettre » part avec le choix : le clavier passe à « Changer… ».
	const relais = useRelais(zone);
	const poser = async (lieuVoulu: () => Promise<string | null | undefined>) => {
		try {
			const lieu = await lieuVoulu();
			if (lieu !== undefined) await agir({ type: 'choisir_dossier_des_nouvelles', source, lieu });
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
	return (
		<div ref={zone} className="nouvelles" {...relais}>
			<span className="discret petit chemin">{fr(source === null ? T.nouvellesSansProjet(montre) : T.nouvellesDans(montre))}</span>
			<Bouton genre="lien" enCours={enCours} aria-label={fr(T.changerLesNouvelles(nom))} onClick={() => void poser(async () => (await plateforme.choisirDossier()) ?? undefined)}>{T.CHANGER_DOSSIER}</Bouton>
			{choisi && <Bouton genre="lien" enCours={enCours} aria-label={fr(T.remettreLesNouvelles(nom))} onClick={() => void poser(async () => null)}>{T.REMETTRE_DOSSIER}</Bouton>}
		</div>
	);
}
