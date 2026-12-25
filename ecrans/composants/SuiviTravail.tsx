// Un travail long, là où il se lance : pourquoi il a raté, où il en est, et le bouton qui le lance puis l'arrête.
import type { LucideIcon } from 'lucide-react';
import type { SuiviTravail } from '../donnees/useTravail.ts';
import { travailEnCours } from '../textes/coquille.ts';
import { fr } from '../textes/francais.ts';
import { ARRETER } from '../textes/video.ts';
import { Bouton } from './Bouton.tsx';
import { Progres } from './Progres.tsx';

export function AvanceeTravail({ travail: { etat, enRoute, erreur }, nom }: { travail: SuiviTravail; nom: string }) {
	const part = etat?.type === 'en_cours' ? etat.part : null;
	return (
		<>
			{erreur !== null && <p className="souci" role="alert">{fr(erreur)}</p>}
			{enRoute && <div><p>{fr(travailEnCours(nom, part))}</p>{part !== null && <Progres nom={nom} part={part} />}</div>}
		</>
	);
}

/** Le même bouton lance puis arrête, et garde le clavier. Le second appui d'un double-clic n'arrête pas ce que le premier vient de lancer. */
export function BoutonTravail({ travail: { enRoute, arreter }, lancer, icone, children }: { travail: SuiviTravail; lancer: () => void; icone?: LucideIcon; children: string }) {
	if (enRoute) return <Bouton className="arrete" enCours={arreter === null} onClick={arreter ?? undefined}>{ARRETER}</Bouton>;
	return <Bouton genre="fort" className="lance" icone={icone} onClick={lancer}>{children}</Bouton>;
}
