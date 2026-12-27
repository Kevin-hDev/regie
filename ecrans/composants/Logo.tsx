// Le logo d'un service, devant son nom : jamais seul, le nom reste ce qui se lit.
import { Globe } from 'lucide-react';
import { Fragment } from 'react';
import { dit } from '../langue/dire.ts';
import type { Compte } from '../plateforme/contrat/Compte.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import { nomReseau } from '../textes/controle.ts';
import { fr } from '../textes/francais.ts';
import { DESSINS, type Service } from './dessinsLogos.ts';
import './logo.css';

export function Logo({ de }: { de: Service }) {
	const trace = DESSINS[de];
	return trace === undefined
		? <Globe className="icone logo" aria-hidden />
		: <svg className="logo" data-de={de} viewBox="0 0 24 24" aria-hidden><path d={trace} /></svg>;
}

export const NomReseau = ({ reseau, compte = null }: { reseau: Reseau; compte?: Compte | null }) => <><Logo de={reseau} />{fr(nomReseau(reseau, compte))}</>;

export const NomsReseaux = ({ reseaux, compte }: { reseaux: Reseau[]; compte?: Compte }) => {
	const virgule = dit(', ');
	return reseaux.map((reseau, rang) => <Fragment key={reseau}>{rang > 0 && virgule.endsWith(' ') && ' '}<span className="nom-reseau"><NomReseau reseau={reseau} compte={compte} />{rang < reseaux.length - 1 && virgule.trimEnd()}</span></Fragment>);
};
