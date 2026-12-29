// Les marques des transitions, à cheval sur leur coupe, au milieu de la piste vidéo.
import { Blend } from 'lucide-react';
import { partDe } from '../../../lecteur/Pistes.tsx';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { fr } from '../../../textes/francais.ts';
import { horloge } from '../../../textes/temps.ts';
import * as T from '../../../textes/transitions.ts';
import { transitions } from './transitions.ts';
import './transitions.css';

export function MarquesTransition({ montage, porteeS, choisi, choisir }: { montage: Montage; porteeS: number; choisi: Id | null; choisir: (id: Id) => void }) {
	return transitions(montage).map(({ id, plan, debutS }) => (
		<span key={id} className="morceau jointure-place" style={{ left: partDe(debutS, porteeS) }}>
			<button type="button" className="jointure" data-partie={id} aria-pressed={choisi === id} aria-label={fr(T.transitionA(T.NOMS_TRANSITIONS[plan.transition!.sorte], horloge(debutS, { dixieme: true })))} onClick={() => choisir(id)}>
				<Blend className="icone petite" aria-hidden />
			</button>
		</span>
	));
}
