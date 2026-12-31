// « Enregistrer ma voix » : chaque étape de la prise, dite et annulable.
import { LoaderCircle, Mic, Square, TriangleAlert } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Menu } from '../../composants/Menu.tsx';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import type { Ecoute } from '../../montage/prise.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/prise.ts';
import { duree } from '../../textes/temps.ts';
import { useEnregistrement } from './useEnregistrement.ts';
import type { EtatMontage } from './useMontage.ts';
import './enregistrer.css';

function Niveau({ ecoute }: { ecoute: Ecoute }) {
	const barre = useRef<HTMLDivElement>(null);
	useEffect(() => {
		let image = 0;
		const suivre = () => {
			const valeur = Math.round(ecoute.niveau() * 100);
			barre.current?.setAttribute('aria-valuenow', String(valeur));
			barre.current?.style.setProperty('--niveau', `${valeur}%`);
			image = requestAnimationFrame(suivre);
		};
		suivre();
		return () => cancelAnimationFrame(image);
	}, [ecoute]);
	return <div ref={barre} className="niveau-micro" role="meter" aria-label={fr(T.NIVEAU)} aria-valuemin={0} aria-valuemax={100} />;
}

/** `remplace` : la voix que cette prise refait ; `aS` : où elle se pose. */
type Props = { montage: EtatMontage; lecteur: LecteurMontage; aS: () => number; remplace?: Id | null };
export function Enregistrer({ montage, lecteur, aS, remplace = null }: Props) {
	const { etape, ouvrir, reessayer, choisirMicro, commencer, arreter, annuler } = useEnregistrement(montage, lecteur, remplace, aS);
	// Le bouton qui avait le clavier est parti avec la prise : elle le rend, sauf si on est allé ailleurs.
	const ouvrirMicro = useRef<HTMLButtonElement>(null);
	const enPrise = etape.a !== 'repos';
	useEffect(() => {
		if (enPrise) return () => { if (document.activeElement === document.body) ouvrirMicro.current?.focus(); };
	}, [enPrise]);
	if (!enPrise) {
		return <div className="enregistrer"><Bouton ref={ouvrirMicro} icone={Mic} disabled={montage.vu.lecture_seule} onClick={() => void ouvrir()}>{remplace === null ? T.ENREGISTRER : T.REFAIRE_PRISE}</Bouton></div>;
	}
	const retour = <Bouton onClick={annuler}>{etape.a === 'panne' ? T.FERMER_PRISE : T.ANNULER_PRISE}</Bouton>;
	const attente = (texte: string) => <p className="discret attend"><LoaderCircle className="icone petite tourne" aria-hidden />{fr(texte)}</p>;
	return (
		<div className="enregistrer" role="group" aria-label={fr(T.ENREGISTRER)}>
			{etape.a === 'demande' && <>{attente(T.DEMANDE)}{retour}</>}
			{etape.a === 'envoi' && attente(T.ENVOI)}
			{etape.a === 'pret' && (
				<>
					<div className="ligne-menu">
						<span className="discret">{fr(T.MICRO)}</span>
						<Menu nom={T.MICRO} texte={etape.ecoute.micros.find(({ id }) => id === etape.ecoute.choisi)?.nom || T.MICRO_SANS_NOM}
							sections={[{ unSeul: true, entrees: etape.ecoute.micros.map(({ id, nom }) => ({ cle: id, texte: nom || T.MICRO_SANS_NOM, coche: id === etape.ecoute.choisi, faire: () => void choisirMicro(id) })) }]} />
					</div>
					<Niveau ecoute={etape.ecoute} />
					<div className="boutons-ligne">{retour}<Bouton genre="fort" icone={Mic} autoFocus onClick={() => void commencer()}>{T.COMMENCER}</Bouton></div>
				</>
			)}
			{etape.a === 'compte' && <><p role="status" className="compte-a-rebours">{fr(T.compte(etape.reste))}</p>{retour}</>}
			{etape.a === 'cours' && (
				<>
					<p role="status">{fr(T.enCours(duree(etape.dureeS)))}</p>
					<Niveau ecoute={etape.ecoute} />
					<Bouton genre="fort" icone={Square} autoFocus onClick={arreter}>{T.ARRETER}</Bouton>
				</>
			)}
			{etape.a === 'panne' && (
				<>
					<p className="panne" role="alert"><TriangleAlert className="icone petite" aria-hidden />{fr(etape.texte)}</p>
					<div className="boutons-ligne">{retour}<Bouton autoFocus onClick={reessayer}>{T.REESSAYER_PRISE}</Bouton></div>
				</>
			)}
		</div>
	);
}
