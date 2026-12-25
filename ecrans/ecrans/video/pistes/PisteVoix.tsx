// Le son de la vidéo sous l'image. Régie en calcule l'onde : la décoder ici demanderait de lire le fichier entier.
import { Volume2, VolumeX } from 'lucide-react';
import { useEffect, useMemo, useRef } from 'react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import { Onde, Piste, balayer } from '../../../lecteur/Pistes.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import type { FichierVu } from '../../../plateforme/contrat/FichierVu.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { REESSAYER } from '../../../textes/etats.ts';
import * as T from '../../../textes/video.ts';

const HAUT = 255;
type Props = { video: Id; fichier: FichierVu; nom: string; /** Les mesures disent que ce fichier est muet. */ sansSon: boolean; lecteur: Lecteur; coupee: boolean; couper: () => void };

export function PisteVoix({ video, fichier: { chemin, octets, modifie_le }, nom, sansSon, lecteur, coupee, couper }: Props) {
	const { donnees, etat, reessayer } = useLecture({ type: 'onde', video, chemin }, { actif: !sansSon });
	// Le nom du fichier ne change pas quand on l'exporte à nouveau : son poids et sa date, si.
	const trace = `${octets} ${modifie_le}`;
	const lue = useRef(donnees === undefined ? trace : null);
	useEffect(() => {
		if (sansSon || lue.current === trace) return;
		lue.current = trace;
		reessayer();
	}, [trace, sansSon]);
	const pics = useMemo(() => donnees?.map((haut) => haut / HAUT), [donnees]);
	const muette = sansSon || donnees?.length === 0;
	const dit = muette ? T.PAS_DE_SON : donnees === undefined ? (etat.erreur ? T.ONDE_ILLISIBLE : T.ONDE_EN_COURS) : null;
	return (
		<Piste nom={nom} className="voix" data-coupee={coupee || undefined} commande={!muette && <BoutonIcone icone={coupee ? VolumeX : Volume2} nom={T.couperVoix(coupee)} aria-pressed={coupee} onClick={couper} />}>
			{!muette && pics && <Onde pics={pics} />}
			<div className="balayage" {...balayer(lecteur)} />
			{dit !== null && <p className="dans-rail"><span>{dit}{etat.erreur && !muette && <button type="button" className="lien" onClick={reessayer}>{REESSAYER}</button>}</span></p>}
		</Piste>
	);
}
