// Une publication de Metricool : où, quand, et ses premiers mots.
import { ExternalLink } from 'lucide-react';
import { type ReactNode, useId } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { BoutonIcone } from '../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { NomsReseaux } from '../../composants/Logo.tsx';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { PublicationVue } from '../../plateforme/contrat/PublicationVue.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/metricool.ts';

/** Le geste fait partir cette ligne, ou ce bouton : le clavier passe à la ligne voisine, sinon au premier bouton de la fenêtre. */
export function garder(bouton: HTMLElement): () => void {
	const partie = bouton.closest('li') ?? bouton;
	return garderClavier(partie, [...chezLesVoisines(partie, 'button'), partie.closest('.feuille-metricool')?.querySelector('button')]);
}

export function Publication({ publication, precision, children }: { publication: PublicationVue; precision?: string; children: ReactNode }) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const maintenant = useMaintenant();
	const texte = useId();
	const lien = Object.values(publication.reseaux).find((un) => un.lien !== '')?.lien;
	const ouvrir = (adresse: string) => void plateforme.ouvrirLien(adresse).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	return (
		<li>
			<div className="laquelle">
				<p id={texte} className="premiers-mots">{fr(publication.texte || T.SANS_TEXTE)}</p>
				<p className="ou-et-quand discret petit"><span><NomsReseaux reseaux={Object.keys(publication.reseaux) as Reseau[]} /></span><span>{fr(T.quand(publication, maintenant))}</span></p>
				{precision !== undefined && <p className="petit">{fr(precision)}</p>}
			</div>
			<div className="gestes" role="group" aria-labelledby={texte}>
				{children}
				{lien !== undefined && <BoutonIcone icone={ExternalLink} nom={T.VOIR} onClick={() => ouvrir(lien)} />}
			</div>
		</li>
	);
}
