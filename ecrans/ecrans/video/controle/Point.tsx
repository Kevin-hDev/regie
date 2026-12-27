// Un point du contrôle : sa marque, ce qui a été trouvé, et de quoi le régler. Vérifié, il tient sur une ligne.
import { CircleAlert, CircleCheck, CircleDashed, CircleHelp, CircleMinus, type LucideIcon } from 'lucide-react';
import { Bouton, BoutonIcone } from '../../../composants/Bouton.tsx';
import { lienInstant } from '../../../coquille/route.ts';
import { deuxPoints } from '../../../langue/ponctuation.ts';
import type { Compte } from '../../../plateforme/contrat/Compte.ts';
import type { EtatPoint } from '../../../plateforme/contrat/EtatPoint.ts';
import type { Lecon } from '../../../plateforme/contrat/Lecon.ts';
import type { PointControle } from '../../../plateforme/contrat/PointControle.ts';
import type { Sujet } from '../../../plateforme/contrat/Sujet.ts';
import { S_ECARTE } from '../../../plateforme/contrat/sujets.ts';
import type { Verdict } from '../../../plateforme/contrat/Verdict.ts';
import type { VideoVue } from '../../../plateforme/contrat/VideoVue.ts';
import * as T from '../../../textes/controle.ts';
import { EXEMPLE_PARTI } from '../../../textes/erreurs.ts';
import { fr } from '../../../textes/francais.ts';
import { Constats } from './Constats.tsx';
import { cleSujet, nomSujet, remedes, type Remede } from './points.ts';

export type GestesPoint = {
	juger: (sujet: Sujet, verdict: Verdict | null, ligne: Element) => void; laisser: (sujet: Sujet) => void;
	remedier: (remede: Remede) => void; montrer: ((secondes: number) => void) | null; regarder: () => void;
};
type Props = { point: PointControle; compte: Compte | null; lecons: Lecon[]; /** null : pas encore lues. */ videos: VideoVue[] | null; gestes: GestesPoint; /** Rien ne tourne : une mesure peut repartir de la ligne. */ mesurable: boolean };

const MARQUES: Record<EtatPoint, LucideIcon> = { a_regler: CircleAlert, pas_verifie: CircleDashed, ecarte: CircleMinus, bon: CircleCheck };
const ligneDe = ({ currentTarget }: { currentTarget: Element }) => currentTarget.closest('li')!;

export function Point({ point, compte, lecons, videos, gestes, mesurable }: Props) {
	const { sujet, etat, constats, decision, pour } = point;
	const Marque = MARQUES[etat];
	const nom = nomSujet(sujet, lecons);
	const exemple = sujet.type === 'lecon' ? lecons.find(({ id }) => id === sujet.lecon)?.consigne.exemple : null;
	const exempleParti = exemple != null && videos !== null && !videos.some(({ id }) => id === exemple.video);
	const reste = etat === 'a_regler' || etat === 'pas_verifie';
	const vu = constats.some(({ type }) => type === 'present');
	return (
		<li data-cle={cleSujet(sujet)} data-etat={etat} tabIndex={-1}>
			<div className="tete-point">
				<Marque className="icone petite marque" role="img" aria-label={T.ETATS[etat]} />
				<span className="nom-point">{fr(nom)}</span>
				{sujet.type === 'volume' && <BoutonIcone className="aide-unites" icone={CircleHelp} nom={T.UNITES} />}
				{decision && !reste && <Bouton genre="lien" aria-label={fr(T.reprendre(nom))} onClick={(clic) => gestes.juger(sujet, null, ligneDe(clic))}>{T.REPRENDRE}</Bouton>}
			</div>
			{etat !== 'bon' && (
				<div className="corps-point">
					{etat === 'ecarte' && <p className="texte-libre">{fr(decision?.raison ? deuxPoints(T.ETATS.ecarte, decision.raison) : T.ETATS.ecarte)}</p>}
					<Constats point={point} compte={compte} montrer={gestes.montrer} />
					{lecons.filter(({ id }) => point.lecons.includes(id)).map(({ id, consigne }) => <p key={id} className="discret">{fr(T.surveille(consigne.phrase))}</p>)}
					{exemple && (exempleParti ? <p className="discret">{fr(EXEMPLE_PARTI)}</p> : <a className="discret" href={lienInstant(exemple.video, exemple.instant_s)}>{fr(T.VOIR_EXEMPLE)}</a>)}
					{reste && (
						<div className="gestes-point">
							{sujet.type === 'zones' && <Bouton onClick={gestes.regarder}>{T.REGARDER}</Bouton>}
							{sujet.type === 'lecon' && <Bouton onClick={(clic) => gestes.juger(sujet, 'bon', ligneDe(clic))}>{T.PAS_LE_CAS}</Bouton>}
							{sujet.type === 'lecon' && !vu && <Bouton onClick={(clic) => gestes.juger(sujet, 'present', ligneDe(clic))}>{T.REVENUE}</Bouton>}
							{remedes(constats).map((remede) => (remede !== 'mesurer' ? <Bouton key={remede} onClick={() => gestes.remedier(remede)}>{T.OUVRIR_VOLET[remede]}</Bouton> : mesurable && <Bouton key={remede} onClick={() => gestes.remedier(remede)}>{T.REFAIRE_MESURE}</Bouton>))}
							{S_ECARTE[sujet.type] && pour !== null && <Bouton genre="lien" aria-label={fr(T.laisser(nom))} onClick={() => gestes.laisser(sujet)}>{T.LAISSER}</Bouton>}
						</div>
					)}
				</div>
			)}
		</li>
	);
}
