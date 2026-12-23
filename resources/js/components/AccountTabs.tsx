import { Link } from '@inertiajs/react';

export type AccountTab = { key: string; label: string; href: string; count?: number };

/**
 * Tab bar for the account hubs (Settings / Wallet & perks / Business /
 * Saved). Tabs are real links to `?tab=` URLs so old page URLs can
 * redirect straight to a tab and every tab stays deep-linkable.
 */
export default function AccountTabs({ tabs, active }: { tabs: AccountTab[]; active: string }) {
    return (
        <nav
            aria-label="Account sections"
            className="-mx-1 mb-6 overflow-x-auto px-1 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
        >
            <div className="flex min-w-max gap-1 border-b border-[var(--color-line)]">
                {tabs.map((tab) => {
                    const isActive = tab.key === active;
                    return (
                        <Link
                            key={tab.key}
                            href={tab.href}
                            aria-current={isActive ? 'page' : undefined}
                            className={`-mb-px border-b-2 px-4 py-2.5 text-sm whitespace-nowrap transition ${
                                isActive
                                    ? 'border-[var(--color-moss)] font-medium text-[var(--color-ink)]'
                                    : 'border-transparent text-[var(--color-muted)] hover:text-[var(--color-ink)]'
                            }`}
                        >
                            {tab.label}
                            {tab.count != null && tab.count > 0 && (
                                <span className="ml-2 rounded-full border border-[var(--color-line)] bg-surface px-2 py-0.5 text-xs text-[var(--color-muted)]">
                                    {tab.count}
                                </span>
                            )}
                        </Link>
                    );
                })}
            </div>
        </nav>
    );
}
