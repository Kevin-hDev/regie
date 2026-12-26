// Les vidéos trouvées, rangées comme sur le disque : on décoche un dossier entier, ou une seule vidéo.
import { ChevronRight } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Case } from '../../composants/Case.tsx';
import type { Role } from '../../plateforme/contrat/Role.ts';
import { fr } from '../../textes/francais.ts';
import { AUCUN_ROLE, ROLES, dossierNomme, fichiersDe, montrerLaSuite, videosDe } from '../../textes/lancement.ts';
import { etage, type Trouvee } from './choix.ts';

const VIDEOS_MONTREES = 5;
const DOSSIERS_MONTRES = 50;
const SUITE = 100;

type Commun = { dehors: (trouvee: Trouvee) => boolean; garder: (trouvees: Trouvee[], oui: boolean) => void };

/** L'état d'une case qui porte plusieurs vidéos. */
export function cochee(trouvees: Trouvee[], dehors: Commun['dehors']): boolean | 'mixte' {
	const sorties = trouvees.filter(dehors).length;
	return sorties === 0 ? true : sorties === trouvees.length ? false : 'mixte';
}

function Dossier({ lieu, ici, dedans, dehors, garder }: Commun & { lieu: string; ici: string; dedans: Trouvee[] }) {
	const [ouvert, setOuvert] = useState(false);
	const nom = lieu.slice(ici.length + 1);
	return (
		<li>
			<div className="trouvee">
				<Case nom={dossierNomme(nom)} coche={cochee(dedans, dehors)} quand={(oui) => garder(dedans, oui)} />
				<button type="button" className="deplier" aria-expanded={ouvert} onClick={() => setOuvert(!ouvert)}>
					<ChevronRight className="icone petite" aria-hidden />
					<b className="coupe">{fr(nom)}</b>
					<span className="discret petit">{videosDe(dedans.length)}</span>
				</button>
			</div>
			{ouvert && <Trouvees trouvees={dedans} ici={lieu} dehors={dehors} garder={garder} />}
		</li>
	);
}

function Video({ trouvee, dehors, garder }: Commun & { trouvee: Trouvee }) {
	const { titre, fichiers, pieces } = trouvee.video;
	return (
		<li className="trouvee">
			<Case nom={titre} coche={!dehors(trouvee)} quand={(oui) => garder([trouvee], oui)} />
			<div>
				<b className="coupe">{fr(titre)}</b>
				<span className="discret petit">{fichiersDe(fichiers)}</span>
				<span className="discret petit roles">{(Object.keys(ROLES) as Role[]).filter((role) => pieces[role]).map((role) => `${ROLES[role]} : ${pieces[role]}`).join(' · ') || AUCUN_ROLE}</span>
			</div>
		</li>
	);
}

export function Trouvees({ trouvees, ici, ...commun }: Commun & { trouvees: Trouvee[]; ici: string }) {
	const { dossiers, seules } = useMemo(() => etage(trouvees, ici), [trouvees, ici]);
	const [suite, setSuite] = useState(0);
	const reste = Math.max(0, dossiers.length - DOSSIERS_MONTRES - suite) + Math.max(0, seules.length - VIDEOS_MONTREES - suite);
	return (
		<ul className="trouvees">
			{dossiers.slice(0, DOSSIERS_MONTRES + suite).map((dossier) => <Dossier key={dossier.lieu} ici={ici} {...dossier} {...commun} />)}
			{seules.slice(0, VIDEOS_MONTREES + suite).map((trouvee) => <Video key={trouvee.dossier} trouvee={trouvee} {...commun} />)}
			{reste > 0 && <li><Bouton genre="lien" onClick={() => setSuite(suite + SUITE)}>{montrerLaSuite(reste)}</Bouton></li>}
		</ul>
	);
}
