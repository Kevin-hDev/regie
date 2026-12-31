// La ligne « Dossier » de la feuille « Exporter » : où le fichier ira, et le choix d'un autre endroit.
import { Bouton } from '../../../composants/Bouton.tsx';
import { useAvis } from '../../../composants/Avis.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/exportMontage.ts';
import { fr } from '../../../textes/francais.ts';

/** `choisi` : null tant que la personne n'en a pas désigné un autre que celui de la vidéo. */
export function DossierExport({ video, choisi, quand }: { video: Id; choisi: string | null; quand: (dossier: string | null) => void }) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const detail = useLecture({ type: 'video', video }).donnees;
	const source = useLecture({ type: 'demarrage' }).donnees?.atelier?.sources.find(({ id }) => id === detail?.vue.source);
	// Comme le moteur (`a_cote`) : à côté du film de départ s'il est là, sinon dans le dossier de la vidéo.
	const film = detail?.musique.depart ?? null;
	const depart = film !== null && (detail!.tronque || detail!.fichiers.some(({ chemin }) => chemin === film)) ? film : null;
	const dedans = depart === null ? detail?.vue.dossier : depart.slice(0, Math.max(depart.lastIndexOf('/'), 0));
	const sien = [source?.nom, dedans].filter(Boolean).join('/');
	// Désigné, le dossier de la vidéo n'est pas « un autre » : rien à garder ni à dire de plus.
	const chezElle = [source?.lieu, dedans].filter(Boolean).join('/');
	const meme = (lieu: string) => lieu.replaceAll('\\', '/').normalize() === chezElle.replaceAll('\\', '/').normalize();
	const changer = async () => {
		try {
			const lieu = await plateforme.choisirDossier();
			if (lieu !== null) quand(meme(lieu) ? null : lieu);
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
	return (
		<div className="champ dossier-export">
			<p className="discret">{fr(T.DOSSIER)}</p>
			<div>
				<p>{choisi ?? sien}</p>
				<Bouton onClick={() => void changer()}>{T.CHANGER_DE_DOSSIER}</Bouton>
				{choisi !== null && <Bouton genre="lien" onClick={() => quand(null)}>{T.REMETTRE_LE_DOSSIER}</Bouton>}
			</div>
			{choisi !== null && <p className="discret">{fr(T.GARDEE_AUSSI)}</p>}
		</div>
	);
}
