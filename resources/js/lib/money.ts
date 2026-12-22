/**
 * Format base-currency minor units in a display currency.
 * `rate` is display units per 1 base unit (decimal from the server);
 * conversion rounds half-up to the display currency's minor unit,
 * matching the server-side rupirate-money conversion.
 */
export function formatMoney(cents: number, currency = 'USD', rate = 1): string {
    const formatter = new Intl.NumberFormat('en-US', {
        style: 'currency',
        currency,
    });
    const digits = formatter.resolvedOptions().maximumFractionDigits ?? 2;
    const convertedMinor = Math.round(cents * rate * 10 ** (digits - 2));
    return formatter.format(convertedMinor / 10 ** digits);
}
