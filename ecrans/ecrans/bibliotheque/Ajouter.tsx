import { Plus } from 'lucide-react';
import { useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { AJOUTER, COPIE_EN_COURS, REFUSES } from '../../textes/bibliotheque.ts';
import { FERMER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import { etAutres } from '../../textes/videos.ts';
import { oublierRefus, useAjouter, useAjouts } from './ajout.ts';

const REFUS_MONTRES = 50;

export function BoutonAjouter({ rayon, genre }: { rayon: Rayon; genre?: 'fort' }) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const ajouter = useAjouter();
	const copie = useAjouts().copies.includes(rayon);
	const [choisit, setChoisit] = useState(false);
	const choisir = () => {
		setChoisit(true);
		plateforme.choisirFichiers(rayon === 'image' ? 'image' : 'son')
			.then((lieux) => void ajouter(rayon, lieux), (cause: unknown) => dire(enErreur(cause).message, { erreur: true }))
			.finally(() => setChoisit(false));
	};
	return <Bouton genre={genre} icone={Plus} enCours={copie || choisit} onClick={choisir}>{copie ? COPIE_EN_COURS : AJOUTER}</Bouton>;
}

/** Plusieurs refus ne tiennent pas dans un avis : chaque fichier, et pourquoi. */
export function FichiersRefuses() {
	const { refuses } = useAjouts();
	if (refuses.length === 0) return null;
	return (
		<Feuille titre={REFUSES} quandFerme={oublierRefus} actions={<Bouton genre="fort" onClick={oublierRefus}>{FERMER}</Bouton>}>
			<ul className="refuses">
				{refuses.slice(0, REFUS_MONTRES).map(({ nom, message }, rang) => <li key={rang}><b>{nom}</b><p className="discret">{fr(message)}</p></li>)}
			</ul>
			{refuses.length > REFUS_MONTRES && <p className="discret petit">{fr(etAutres(refuses.length - REFUS_MONTRES))}</p>}
		</Feuille>
	);
}
