// Choisir la licence en lisant ce que chacune demande. Régie ne dit jamais « tu as le droit » : elle dit ce que la licence notée demande.
import { ExternalLink } from 'lucide-react';
import { Fragment, useLayoutEffect, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Capsule } from '../../composants/Capsule.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { ChampDate } from '../../composants/ChampDate.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Liste } from '../../composants/Liste.tsx';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Element } from '../../plateforme/contrat/Element.ts';
import type { Licence } from '../../plateforme/contrat/Licence.ts';
import type { LicenceConnue } from '../../plateforme/contrat/LicenceConnue.ts';
import { LICENCES } from '../../plateforme/contrat/licences.ts';
import type { VersionCc } from '../../plateforme/contrat/VersionCc.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { useGeste } from './geste.ts';
import { aFin, aPrecision, aVersion, exigePrecision, lueLe, noterLicence, saisieDe, VERSION_LUE, type Erreurs, type Saisie } from './licence.ts';

const VERSIONS: VersionCc[] = ['4.0', '3.0', '2.5', '2.0'];

function Demande({ connue, version }: { connue: LicenceConnue; version: VersionCc }) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const { licence, nom, resume, lien } = connue;
	const luLe = lueLe(licence, version);
	return (
		<>
			<h3>{fr(nom)}</h3>
			<dl className="fiche-lue">
				{(['citer', 'commercial', 'modifier'] as const).map((quoi) => <Fragment key={quoi}><dt>{fr(T.CE_QU_ELLE_DEMANDE[quoi])}</dt><dd>{fr(T.REPONSES[connue[quoi]])}</dd></Fragment>)}
			</dl>
			<p>{fr(resume)}</p>
			{luLe !== null && <p className="discret petit">{fr(T.luLe(luLe))}</p>}
			{lien !== null && <Bouton genre="lien" icone={ExternalLink} onClick={() => void plateforme.ouvrirLien(lien).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }))}>{T.TEXTE_OFFICIEL}</Bouton>}
		</>
	);
}

export function FenetreLicence({ element: { id, licence: notee }, quandFerme }: { element: Element; quandFerme: () => void }) {
	const { modifier, enCours } = useGeste(id);
	const [saisie, setSaisie] = useState<Saisie>(() => saisieDe(notee));
	const [erreurs, setErreurs] = useState<Erreurs>({});
	const connue = LICENCES.find(({ licence }) => licence === saisie.licence);
	const liste = useRef<HTMLDivElement>(null);
	// La fenêtre met d'elle-même le clavier dans son premier champ : ici, on commence par choisir.
	useLayoutEffect(() => liste.current!.querySelector<HTMLElement>('[tabindex="0"]')?.focus(), []);
	const changer = (suite: Partial<Saisie>) => { setSaisie((avant) => ({ ...avant, ...suite })); setErreurs({}); };
	const noter = async (voulue: Saisie) => {
		const pret = noterLicence(voulue);
		if (!('licence' in pret)) return setErreurs(pret);
		if (await modifier({ type: 'licence', licence: pret.licence })) quandFerme();
	};
	return (
		<Feuille large titre={T.LICENCE} quandFerme={quandFerme} actions={(
			<>
				{notee !== null && <Bouton enCours={enCours} onClick={() => void noter({ ...saisie, licence: null })}>{T.EFFACER_LICENCE}</Bouton>}
				<Bouton genre="fort" enCours={enCours} disabled={connue === undefined} onClick={() => void noter(saisie)}>{T.NOTER_LICENCE}</Bouton>
			</>
		)}>
			<div className="choix-licence">
				<div ref={liste} className="defile">
					<Liste nom={T.LICENCES_CONNUES} elements={LICENCES} cle={({ licence }) => licence} choisi={saisie.licence} quandChoisi={(licence) => changer({ licence: licence as Licence })} rendu={({ nom }) => <span>{fr(nom)}</span>} />
				</div>
				<div className="defile licence-lue" tabIndex={-1}>
					{connue === undefined ? <p className="discret">{fr(T.CHOISIR_LICENCE)}</p> : (
						<>
							<Demande connue={connue} version={saisie.version} />
							{aVersion(connue.licence) && (
								<div className="champ">
									<p className="discret" aria-hidden>{T.VERSION}</p>
									<Capsule pleine nom={T.VERSION} choix={VERSIONS.map((valeur) => ({ valeur, texte: valeur }))} valeur={saisie.version} quand={(version) => changer({ version })} />
									{saisie.version !== VERSION_LUE && <p className="discret">{fr(T.VERSION_LUE)}</p>}
								</div>
							)}
							{aPrecision(connue.licence) && <Champ nom={exigePrecision(connue.licence) ? T.PRECISION.exigee : T.PRECISION.libre} valeur={saisie.precision} quand={(precision) => changer({ precision })} max={NOM_CARACTERES} exemple={exigePrecision(connue.licence) ? T.PRECISION_EXEMPLE.exigee : T.PRECISION_EXEMPLE.libre} erreur={erreurs.precision} fige={enCours} />}
							{aFin(connue.licence) && <ChampDate nom={T.FIN} valeur={{ jour: saisie.fin }} quand={({ jour = '' }) => changer({ fin: jour })} faux={{ jour: erreurs.fin }} fige={enCours} />}
						</>
					)}
				</div>
			</div>
		</Feuille>
	);
}
