// L'image d'un fichier du montage : prise dans sa bande d'images, ou le fichier lui-même pour une photo.
import { Film, LoaderCircle, TriangleAlert } from 'lucide-react';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { MediaMontage } from '../../plateforme/contrat/MediaMontage.ts';
import type { MediaVu } from '../../plateforme/contrat/MediaVu.ts';

/** La bande range `nombre` images en `colonnes` : on montre celle du milieu, qui n'est pas un fondu du début. */
export function Vignette({ media, vu }: { media: MediaMontage; vu: MediaVu | undefined }) {
	const plateforme = usePlateforme();
	if (media.genre === 'son') return null;
	const bande = vu?.bande;
	if (bande) {
		const lignes = Math.ceil(bande.nombre / bande.colonnes);
		const rang = Math.floor(bande.nombre / 2);
		const place = (ici: number, total: number) => (total > 1 ? (ici / (total - 1)) * 100 : 0);
		const couchee = bande.largeur > bande.hauteur;
		return <span className="vignette-bande" style={{ aspectRatio: `${bande.largeur} / ${bande.hauteur}`, width: couchee ? 'auto' : '100%', height: couchee ? '100%' : 'auto', backgroundImage: `url("${plateforme.media(bande.adresse)}")`, backgroundSize: `${bande.colonnes * 100}% ${lignes * 100}%`, backgroundPosition: `${place(rang % bande.colonnes, bande.colonnes)}% ${place(Math.floor(rang / bande.colonnes), lignes)}%` }} />;
	}
	const photo = media.genre === 'image' ? vu?.legere ?? vu?.original : null;
	if (photo) return <img src={plateforme.media(photo)} alt="" loading="lazy" draggable={false} />;
	if (vu?.panne) return <span title={vu.panne}><TriangleAlert className="icone" role="img" aria-label={vu.panne} /></span>;
	return vu === undefined || vu.fichier === 'present' ? <LoaderCircle className="icone tourne" aria-hidden /> : <Film className="icone" aria-hidden />;
}
