import { ChevronDown, type LucideIcon } from 'lucide-react';
import { useId, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { deuxPoints } from '../langue/ponctuation.ts';
import { fr } from '../textes/francais.ts';
import { CoucheMenu, type Entree, type Section } from './CoucheMenu.tsx';
import { Infobulle } from './Infobulle.tsx';

export type { Entree, Section };
type Props = {
	nom: string; texte?: string; /** Un logo, devant le texte. */ avant?: ReactNode; icone?: LucideIcon; sections: Section[]; actif?: boolean;
	/** Un bouton d'une autre allure, posé dans un dessin. */ classe?: string; style?: CSSProperties; /** Son nom au survol et au clavier. */ bulle?: boolean; /** En plus d'ouvrir le menu. */ auClic?: () => void; /** Une recherche au-dessus des choix. */ entete?: ReactNode;
};

/** Un bouton qui ouvre des choix. coche absente : une action ; présente : un choix, seul (unSeul) ou combinable. */
export function Menu({ nom, texte, avant, icone: Icone, sections, actif = false, classe, style, bulle = false, auClic, entete }: Props) {
	const id = useId();
	const bouton = useRef<HTMLButtonElement>(null);
	const couche = useRef<HTMLDivElement>(null);
	const [ouvert, setOuvert] = useState(false);
	const declencheur = (
		<button ref={bouton} type="button" className={classe ?? `bouton-menu ${texte ? '' : 'seul'}`} style={style} data-actif={actif || undefined} popoverTarget={id} aria-haspopup="menu" aria-expanded={ouvert} aria-label={fr(texte && texte !== nom ? deuxPoints(nom, texte) : nom)} onClick={auClic}>
			{Icone && <Icone className="icone" aria-hidden />}
			{texte && <><span className="coupe">{avant}{fr(texte)}</span><ChevronDown className="icone petite" aria-hidden /></>}
		</button>
	);
	return (
		<>
			{bulle ? <Infobulle texte={nom}>{declencheur}</Infobulle> : declencheur}
			<CoucheMenu couche={couche} id={id} nom={nom} sections={sections} ancre={() => bouton.current} quandBascule={setOuvert} quandChoisi={() => bouton.current?.focus()} entete={entete} />
		</>
	);
}
