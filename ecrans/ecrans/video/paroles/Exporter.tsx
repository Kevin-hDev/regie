// Les sous-titres dans un fichier, là où la personne le demande. Une correction en route part d'abord.
import { Download } from 'lucide-react';
import { useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { aSonTour } from '../../../donnees/envois.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { FormatSousTitres } from '../../../plateforme/contrat/FormatSousTitres.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { dossierEcrit } from '../../../textes/bibliotheque.ts';
import * as T from '../../../textes/paroles.ts';

export function Exporter({ video }: { video: Id }) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const { agir } = useAction();
	/** Un seul dialogue à la fois : le second appui en ouvrirait un autre. */
	const choisit = useRef(false);
	const exporter = async (format: FormatSousTitres) => {
		if (choisit.current) return;
		choisit.current = true;
		try {
			const lieu = await plateforme.choisirDossier();
			if (lieu === null) return;
			const { nom } = await aSonTour(video, () => agir({ type: 'exporter_sous_titres', video, format, lieu }));
			dire(dossierEcrit(nom, lieu), { reste: true });
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		} finally {
			choisit.current = false;
		}
	};
	const entrees = (Object.keys(T.FORMATS) as FormatSousTitres[]).map((format) => ({ cle: format, texte: T.FORMATS[format], faire: () => void exporter(format) }));
	return <Menu nom={T.EXPORTER} texte={T.EXPORTER} icone={Download} sections={[{ titre: T.A_QUOI_SERVENT, entrees }]} />;
}
