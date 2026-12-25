// À propos : la version, la licence, le code, et la nouvelle version quand il y en a une.
import { useQueryClient } from '@tanstack/react-query';
import { CircleArrowUp } from 'lucide-react';
import { useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/aPropos.ts';
import { fr } from '../../textes/francais.ts';
import { Licences } from './Licences.tsx';

export function APropos({ version }: { version: string }) {
	const { donnees: vue, etat, reessayer } = useLecture({ type: 'version' });
	const { agir } = useAction();
	const client = useQueryClient();
	const plateforme = usePlateforme();
	const dire = useAvis();
	const [licences, setLicences] = useState(false);
	const ouvrir = (lien: string) => void plateforme.ouvrirLien(lien).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	const prevenir = (oui: boolean) => {
		agir({ type: 'chercher_versions', oui }).then(
			(neuve) => client.setQueryData(cleDe({ type: 'version' }), neuve),
			// Éteint l'est même quand le réglage ne s'écrit pas : l'ancienne vue mentirait.
			(cause) => { dire(enErreur(cause).message, { erreur: true }); reessayer(); },
		);
	};
	return (
		<section aria-label={T.A_PROPOS}>
			<h2>{T.A_PROPOS}</h2>
			<p>{fr(T.PHRASE)}</p>
			<p className="discret petit">{T.version(version)}</p>
			<Zone etat={etat} vide={vue === undefined} siVide={null} reessayer={reessayer}>
				{vue && vue.nouvelle !== null && <Bandeau icone={CircleArrowUp} texte={T.sortie(vue.nouvelle)} action={<Bouton genre="fort" onClick={() => ouvrir(vue.page)}>{T.VOIR_PAGE}</Bouton>} />}
			</Zone>
			<div className="boutons">
				{vue && <Bouton onClick={() => ouvrir(vue.depot)}>{T.VOIR_CODE}</Bouton>}
				<Bouton onClick={() => setLicences(true)}>{T.LICENCES}</Bouton>
			</div>
			{vue && (
				<>
					<Interrupteur nom={T.PREVENIR} valeur={vue.chercher} quand={prevenir} />
					<p className="discret petit">{fr(T.NOTE_PREVENIR)}</p>
				</>
			)}
			{licences && <Licences quandFerme={() => setLicences(false)} />}
		</section>
	);
}
