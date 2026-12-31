// Mes dossiers.
import { RefreshCw, Trash2 } from 'lucide-react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Etat } from '../../composants/Etat.tsx';
import { dedans } from '../../donnees/dedans.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { SourceVue } from '../../plateforme/contrat/SourceVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import { ABSENT, AUCUN_DOSSIER, DOSSIERS, DOSSIER_RETIRE, RELIRE, RETROUVER, bilan, retirerDossier } from '../../textes/reglages.ts';
import { nombreSons } from '../../textes/sons.ts';
import { nombreVideos } from '../../textes/videos.ts';
import { BoutonAjout } from '../videos/Depot.tsx';
import { Nouvelles } from './Nouvelles.tsx';

export function Dossiers({ sources, atelier }: { sources: SourceVue[]; /** Le dossier de Régie : ce qui y est garde ses vidéos. */ atelier: string }) {
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const tenter = async (geste: () => Promise<void>) => {
		try {
			await geste();
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
	const retirer = (source: SourceVue, ligne: Element) => {
		const rendre = garderClavier(ligne, [...chezLesVoisines(ligne, '.rond'), ligne.closest('section')!.querySelector<HTMLElement>('.boutons button')]);
		return tenter(async () => { direAvecAnnuler(DOSSIER_RETIRE, await agir({ type: 'retirer_source', source: source.id })); rendre(); });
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
						<span className="discret petit">{source.usage === 'videos' ? nombreVideos(source.videos) : source.presente && source.sons !== null && nombreSons(source.sons)}</span>
						{!source.presente && <Bouton onClick={() => tenter(async () => { const lieu = await plateforme.choisirDossier(); if (lieu !== null) dire(bilan(await agir({ type: 'retrouver_source', source: source.id, lieu }))); })}>{RETROUVER}</Bouton>}
						<BoutonIcone icone={Trash2} nom={retirerDossier(source.nom)} onClick={({ currentTarget }) => retirer(source, currentTarget.closest('li')!)} />
						{source.usage === 'videos' && source.decoupe === 'dossier' && source.presente && !dedans(source.lieu, atelier) && <Nouvelles source={source.id} nom={source.nom} naissent={source.nouvelles} />}
					</li>
				))}
			</ul>
			<div className="boutons">
				<BoutonAjout />
				{sources.length > 0 && <Bouton icone={RefreshCw} enCours={enCours} onClick={() => tenter(async () => void dire(bilan(await agir({ type: 'relire_sources' }))))}>{RELIRE}</Bouton>}
			</div>
		</section>
	);
}
