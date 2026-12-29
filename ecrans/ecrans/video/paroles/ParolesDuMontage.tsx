// Quand le montage porte des sous-titres, ils se lisent ici aussi, et se corrigent au montage.
import { Scissors } from 'lucide-react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { aller, lienMontage } from '../../../coquille/route.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { fr } from '../../../textes/francais.ts';
import { CORRIGER_AU_MONTAGE, PAROLES_DU_MONTAGE } from '../../../textes/montageDessus.ts';
import { horloge } from '../../../textes/temps.ts';
import './paroles.css';

/** Au-delà, la liste se coupe : un montage de deux heures en a des milliers. */
const MONTREES_MAX = 500;

export function ParolesDuMontage({ video }: { video: Id }) {
	// La même lecture que le volet d'écoute, en dessous : rien de plus n'est demandé au moteur.
	const phrases = useLecture({ type: 'paroles', video }).donnees?.du_montage ?? [];
	if (phrases.length === 0) return null;
	return (
		<section className="paroles-du-montage" aria-label={fr(PAROLES_DU_MONTAGE)}>
			<h3 className="discret petit">{fr(PAROLES_DU_MONTAGE)}</h3>
			<ul>
				{phrases.slice(0, MONTREES_MAX).map((phrase) => <li key={`${phrase.id} ${phrase.debut_s}`}><span className="discret petit">{horloge(phrase.debut_s)}</span><p>{phrase.mots.map((mot) => mot.texte).join(' ')}</p></li>)}
			</ul>
			<Bouton icone={Scissors} onClick={() => aller(lienMontage(video))}>{CORRIGER_AU_MONTAGE}</Bouton>
		</section>
	);
}
