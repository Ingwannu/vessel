// The plan cards and pinned sidebar share one report order. Only exact
// report IDs affect saved choices, never a source or account display label.
import type { UsagePreferences } from "../../wire/bridge";
import type { SourceReportEntry, UsageReports } from "../../wire/proto";

export function orderedUsageCards(
  reports: UsageReports,
  prefs: UsagePreferences,
  locale: string,
): SourceReportEntry[] {
  const order = new Map(prefs.card_order.map((id, rank) => [id, rank]));
  const names = new Intl.Collator(locale);
  return reports.reports
    .filter(({ source }) => {
      const descriptor = reports.sources.find(({ id }) => id === source);
      return descriptor === undefined || descriptor.availability === "enabled";
    })
    .sort((a, b) => {
      const rankDifference =
        (order.get(a.id) ?? prefs.card_order.length) -
        (order.get(b.id) ?? prefs.card_order.length);
      if (rankDifference !== 0) return rankDifference;
      const bySource = names.compare(a.source_label, b.source_label);
      if (bySource !== 0) return bySource;
      const byAccount = names.compare(
        a.account_label ?? "",
        b.account_label ?? "",
      );
      if (byAccount !== 0) return byAccount;
      return a.id.localeCompare(b.id);
    });
}

export function visibleUsageReports(
  reports: UsageReports,
  prefs: UsagePreferences,
  locale: string,
): UsageReports {
  return {
    ...reports,
    reports: orderedUsageCards(reports, prefs, locale).filter(
      ({ id }) => prefs.card_visibility[id] !== false,
    ),
  };
}

/** The existing sidebar only shows current windows, including a successful
 * report still visible during its refresh. Card failures remain in Usage. */
export function summaryUsageReports(
  reports: UsageReports,
  prefs: UsagePreferences,
  locale: string,
): UsageReports {
  const visible = visibleUsageReports(reports, prefs, locale);
  return {
    ...visible,
    reports:
      visible.policy === "off"
        ? []
        : visible.reports.filter(
            ({ state }) =>
              state.state === "available" ||
              (state.state === "refreshing" &&
                state.origin === "available" &&
                state.retained !== null),
          ),
  };
}
