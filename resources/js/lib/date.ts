/**
 * Locale-aware date formatting. The active store locale is mirrored onto
 * <html lang> by the layouts, so dates follow the customer's language
 * instead of a hardcoded en-US numeric format.
 */
function activeLocale(): string {
    if (typeof document !== 'undefined' && document.documentElement.lang) {
        return document.documentElement.lang;
    }
    return 'en';
}

function parseDate(value: string): Date {
    // Date-only values (booking slot dates) must not shift across timezones.
    const dateOnly = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
    if (dateOnly) {
        return new Date(Number(dateOnly[1]), Number(dateOnly[2]) - 1, Number(dateOnly[3]));
    }
    const normalized = value.includes('T') ? value : value.replace(' ', 'T');
    return new Date(normalized);
}

export function formatDate(value?: string | null, withTime = true): string {
    if (!value) return '—';
    const date = parseDate(value);
    if (Number.isNaN(date.getTime())) return value;

    try {
        return new Intl.DateTimeFormat(activeLocale(), {
            month: 'short',
            day: 'numeric',
            year: 'numeric',
            ...(withTime ? { hour: 'numeric', minute: '2-digit' } : {}),
        }).format(date);
    } catch {
        return new Intl.DateTimeFormat('en', {
            month: 'short',
            day: 'numeric',
            year: 'numeric',
            ...(withTime ? { hour: 'numeric', minute: '2-digit' } : {}),
        }).format(date);
    }
}

export function formatDateShort(value?: string | null): string {
    return formatDate(value, false);
}

export function formatUnixDateTime(seconds?: number | null): string {
    if (!seconds) return '—';
    return formatDate(new Date(seconds * 1000).toISOString());
}
