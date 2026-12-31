// Les deux coins qu'un fondu retire à ce qui est posé sur une piste, en centièmes de sa longueur.
export function Fondus({ debut, fin }: { debut: number; fin: number }) {
	return (
		<svg className="fondus" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden>
			{debut > 0 && <polygon points={`0,0 ${Math.min(100, debut)},0 0,100`} />}
			{fin > 0 && <polygon points={`100,0 ${Math.max(0, 100 - fin)},0 100,100`} />}
		</svg>
	);
}
