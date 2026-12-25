// Mes dossiers de vidéos.
import { FolderPlus, RefreshCw, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Etat } from '../../composants/Etat.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { SourceVue } from '../../plateforme/contrat/SourceVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import { ABSENT, AJOUTER, AUCUN_DOSSIER, DOSSIERS, DOSSIER_RETIRE, RELIRE, RETROUVER, bilan, retirerDossier } from '../../textes/reglages.ts';
import { nombreVideos } from '../../textes/videos.ts';
import { AjoutDossier } from '../videos/Depot.tsx';

export function Dossiers({ sources }: { sources: SourceVue[] }) {
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const [nouveau, setNouveau] = useState<string | null>(null);
	const tenter = async (geste: () => Promise<void>) => {
		try {
			await geste();
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
	return (
		<section aria-label={DOSSIERS}>
			<h2>{DOSSIERS}</h2>
			{sources.length === 0 && <p className="discret">{fr(AUCUN_DOSSIER)}</p>}
			<ul className="rangees">
				{sources.map((source) => (
					<li key={source.id}>
						<div className="nom">
							<b className="coupe">{source.nom}</b>
							<span className="discret petit chemin">{source.lieu}</span>
						</div>
						{!source.presente && <Etat genre="erreur" texte={ABSENT} />}
						<span className="discret petit">{nombreVideos(source.videos)}</span>
						{!source.presente && <Bouton onClick={() => tenter(async () => { const lieu = await plateforme.choisirDossier(); if (lieu !== null) dire(bilan(await agir({ type: 'retrouver_source', source: source.id, lieu }))); })}>{RETROUVER}</Bouton>}
						<BoutonIcone icone={Trash2} nom={retirerDossier(source.nom)} onClick={() => tenter(async () => direAvecAnnuler(DOSSIER_RETIRE, await agir({ type: 'retirer_source', source: source.id })))} />
					</li>
				))}
			</ul>
			<div className="boutons">
				<Bouton icone={FolderPlus} onClick={() => tenter(async () => setNouveau(await plateforme.choisirDossier()))}>{AJOUTER}</Bouton>
				{sources.length > 0 && <Bouton icone={RefreshCw} enCours={enCours} onClick={() => tenter(async () => dire(bilan(await agir({ type: 'relire_sources' }))))}>{RELIRE}</Bouton>}
			</div>
			{nouveau !== null && <AjoutDossier key={nouveau} lieu={nouveau} quandFerme={() => setNouveau(null)} />}
		</section>
	);
}
