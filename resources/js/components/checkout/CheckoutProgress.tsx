import type { CheckoutStep } from './CheckoutShared';

export function CheckoutProgress({ steps }: { steps: CheckoutStep[] }) {
    return (
        <nav aria-label="Checkout progress" className="mt-8">
            <ol className="flex flex-wrap items-center gap-x-2 gap-y-2">
                {steps.map((step, index) => (
                    <li key={step.id} className="flex items-center gap-2">
                        <button
                            type="button"
                            onClick={() =>
                                document.getElementById(step.id)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
                            }
                            className="inline-flex min-h-10 items-center gap-2 rounded-full border border-[var(--color-line)] bg-surface px-4 py-2 text-sm transition hover:border-[var(--color-moss)]"
                        >
                            <span
                                className={`h-2 w-2 rounded-full ${
                                    step.state === 'complete'
                                        ? 'bg-[var(--color-moss)]'
                                        : step.state === 'attention'
                                          ? 'bg-danger'
                                          : 'bg-[var(--color-muted)]/50'
                                }`}
                                aria-hidden="true"
                            />
                            <span className="font-medium">
                                {index + 1}. {step.label}
                            </span>
                            <span className="text-xs text-[var(--color-muted)]">
                                {step.state === 'complete'
                                    ? 'Complete'
                                    : step.state === 'attention'
                                      ? 'Check fields'
                                      : 'To do'}
                            </span>
                        </button>
                        {index < steps.length - 1 && (
                            <span className="hidden h-px w-4 bg-[var(--color-line)] sm:block" aria-hidden="true" />
                        )}
                    </li>
                ))}
            </ol>
        </nav>
    );
}

export function CheckoutErrorSummary({
    errorEntries,
    fieldLabel,
    onJump,
}: {
    errorEntries: [string, string][];
    fieldLabel: Record<string, string>;
    onJump: (field: string) => void;
}) {
    return (
        <>
            {errorEntries.length > 0 && (
                <div
                    id="checkout-errors"
                    role="alert"
                    className="scroll-mt-36 rounded-[2px] border border-danger-line bg-danger-soft p-5"
                >
                    <p className="flex items-center gap-2 text-sm font-medium text-danger-dark">
                        <span className="h-2 w-2 rounded-full bg-danger" aria-hidden="true" />
                        {errorEntries.length} {errorEntries.length === 1 ? 'field needs' : 'fields need'} attention
                        before you can place this order
                    </p>
                    <ul className="mt-3 space-y-1.5 text-sm">
                        {errorEntries.map(([field, message]) => (
                            <li key={field}>
                                <button
                                    type="button"
                                    onClick={() => onJump(field)}
                                    className="text-left text-danger-dark underline underline-offset-4"
                                >
                                    {fieldLabel[field] ?? field}: {message}
                                </button>
                            </li>
                        ))}
                    </ul>
                </div>
            )}
        </>
    );
}
