// La couverture au format de la vidéo, avec la part que la grille du profil en montre.
import { ImagePlus } from 'lucide-react';
import { useLayoutEffect, useRef } from 'react';
import * as T from '../../../textes/couverture.ts';
import { fr } from '../../../textes/francais.ts';

export type Image = { type: 'adresse'; adresse: string } | { type: 'toile'; toile: HTMLCanvasElement } | { /** Un fichier choisi sur l'ordinateur : aucune adresse ne permet de le montrer ici. */ type: 'nom'; nom: string };
const GRILLE = 3 / 4;

function Toile({ toile }: { toile: HTMLCanvasElement }) {
	const place = useRef<HTMLDivElement>(null);
	useLayoutEffect(() => { place.current?.replaceChildren(toile); }, [toile]);
	return <div ref={place} className="toile" role="img" aria-label={T.IMAGE} />;
}

export function Apercu({ image, format }: { image: Image | null; /** null : un son, sa couverture est carrée. */ format: number | null }) {
	const rapport = format ?? 1;
	const enHaut = `${Math.max(0, (1 - rapport / GRILLE) / 2) * 100}%`;
	const aCote = `${Math.max(0, (1 - GRILLE / rapport) / 2) * 100}%`;
	return (
		<div className="apercu-couverture" data-vide={image === null || undefined} style={{ aspectRatio: rapport, '--rapport': rapport } as React.CSSProperties}>
			{image === null && <p><ImagePlus className="icone" aria-hidden />{fr(T.DEPOSER)}</p>}
			{image?.type === 'nom' && <p>{fr(T.sansApercu(image.nom))}</p>}
			{image?.type === 'toile' && <Toile toile={image.toile} />}
			{image?.type === 'adresse' && <><img className="fond" src={image.adresse} alt="" /><img src={image.adresse} alt={T.IMAGE} /></>}
			{format !== null && image !== null && image.type !== 'nom' && <span className="zone-grille" style={{ inset: `${enHaut} ${aCote}` }} aria-hidden />}
		</div>
	);
}
