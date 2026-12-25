// Le code à scanner : noir sur blanc, avec sa marge de quatre carrés, quel que soit le thème.
import { CODE } from '../../textes/envoi.ts';

const MARGE = 4;

export function CodeScanner({ code }: { code: string[] }) {
	const cote = code.length + 2 * MARGE;
	const noirs = code.flatMap((rangee, y) => [...rangee].map((carre, x) => (carre === '1' ? `M${x + MARGE} ${y + MARGE}h1v1h-1z` : ''))).join('');
	return (
		<svg className="code-scanner" viewBox={`0 0 ${cote} ${cote}`} shapeRendering="crispEdges" role="img" aria-label={CODE}>
			<rect width={cote} height={cote} className="fond" />
			<path d={noirs} />
		</svg>
	);
}
