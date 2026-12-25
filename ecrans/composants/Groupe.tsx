import { ChevronRight } from 'lucide-react';
import { useId, useState, type ReactNode } from 'react';
import { lirePreference, noterPreference } from '../donnees/preferences.ts';
import { fr } from '../textes/francais.ts';
import { Infobulle } from './Infobulle.tsx';
import './groupe.css';

type Props = { nom: string; memoire: string; resume?: string; action?: ReactNode; children: ReactNode };

/** Un groupe qui se replie, et que cet écran retient replié ou ouvert (memoire). */
export function Groupe({ nom, memoire, resume, action, children }: Props) {
	const id = useId();
	const [ouvert, setOuvert] = useState(() => lirePreference(`groupe-${memoire}`) !== false);
	const basculer = () => { noterPreference(`groupe-${memoire}`, !ouvert); setOuvert(!ouvert); };
	return (
		<section className="groupe" data-ouvert={ouvert}>
			<header>
				<h2><button type="button" aria-expanded={ouvert} aria-controls={id} onClick={basculer}><ChevronRight className="icone petite" aria-hidden />{fr(nom)}</button></h2>
				{resume && <Infobulle texte={resume} siCoupe><p className="discret coupe">{fr(resume)}</p></Infobulle>}
				{action}
			</header>
			<div id={id} hidden={!ouvert}>{ouvert && children}</div>
		</section>
	);
}
