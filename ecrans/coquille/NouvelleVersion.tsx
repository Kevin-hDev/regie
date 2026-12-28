// Au-dessus des réglages : la version sortie, installée d'un clic. Rien quand Régie est à jour.
import { X } from 'lucide-react';
import { useAvis } from '../composants/Avis.tsx';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Infobulle } from '../composants/Infobulle.tsx';
import { useLecture } from '../donnees/useLecture.ts';
import { usePlateforme } from '../plateforme/contexte.tsx';
import { enErreur } from '../plateforme/plateforme.ts';
import { EN_ATTENTE, GENRES, arreter as nomArret } from '../textes/coquille.ts';
import { fr } from '../textes/francais.ts';
import * as T from '../textes/nouvelleVersion.ts';
import { IconeVersion } from './IconeVersion.tsx';
import { useInstallation } from './useInstallation.ts';

export function NouvelleVersion() {
	const { donnees: vue } = useLecture({ type: 'version' });
	const { etat, enRoute, installer, arreter } = useInstallation();
	const plateforme = usePlateforme();
	const dire = useAvis();
	const numero = vue?.nouvelle ?? null;
	// Finie, Régie est en train de se fermer.
	const partie = enRoute || etat?.type === 'fini';
	if (vue === undefined || numero === null || !(vue.chercher || partie)) return null;
	const part = etat?.type === 'fini' ? 1 : etat?.type === 'en_cours' ? etat.part : 0;
	const cliquer = () => {
		if (partie) return;
		if (!vue.installable) return void plateforme.ouvrirLien(vue.page).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
		installer();
	};
	const texte = partie ? (part < 1 ? T.recoit : T.prete) : vue.installable ? T.installer : T.voir;
	return (
		<div className="nouvelle-version">
			<Infobulle texte={texte(numero)}>
				<button type="button" className="version-sortie" aria-label={fr(texte(numero))} aria-disabled={partie || undefined} onClick={cliquer}>
					<IconeVersion tourne={partie} />
					<span className="coupe">{numero}</span>
				</button>
			</Infobulle>
			{partie && <em>{fr(part < 1 ? `${Math.floor(part * 100)} %` : EN_ATTENTE)}</em>}
			{arreter && <BoutonIcone icone={X} nom={nomArret(GENRES.mise_a_jour)} onClick={arreter} />}
		</div>
	);
}
