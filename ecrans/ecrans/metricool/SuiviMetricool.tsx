// Un seul suivi pour toute la fenêtre : il relit quelle que soit la page, et celles qui montrent Metricool partagent le même état.
import { createContext, use, type ReactNode } from 'react';
import { useMetricool, type LectureMetricool } from './useMetricool.ts';

const Suivi = createContext<LectureMetricool | null>(null);

export function SuiviMetricool({ children }: { children: ReactNode }) {
	return <Suivi value={useMetricool()}>{children}</Suivi>;
}

export function useSuiviMetricool(): LectureMetricool {
	const suivi = use(Suivi);
	if (suivi === null) throw new Error('SuiviMetricool manque au-dessus de cette page');
	return suivi;
}
