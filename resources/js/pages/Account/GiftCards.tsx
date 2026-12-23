import { router } from '@inertiajs/react';
import { formatDateShort } from '../../lib/date';
import { useState } from 'react';
import { formatMoney } from '../../lib/money';

type GiftCard = {
    id: number;
    code: string;
    initial_amount_cents: number;
    balance_cents: number;
    currency: string;
    status: string;
    recipient_email?: string | null;
    deliver_at?: string | null;
    delivered_at?: string | null;
    expires_at?: string | null;
    purchased_by_you: boolean;
};

type Checked = {
    found: boolean;
    balance_cents?: number;
    currency?: string;
    status?: string;
    expires_at?: string | null;
} | null;

export function GiftCardsSection({ giftCards, checkedCard }: { giftCards: GiftCard[]; checkedCard?: Checked }) {
    const [code, setCode] = useState('');

    return (
        <>
            <div className="rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5">
                <h2 className="font-serif text-2xl tracking-tight">Check a balance</h2>
                <div className="mt-4 flex max-w-md gap-2">
                    <input
                        value={code}
                        onChange={(e) => setCode(e.target.value)}
                        placeholder="GIFT-XXXX-XXXX-XXXX-XXXX"
                        className="min-w-0 flex-1 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm"
                    />
                    <button
                        type="button"
                        onClick={() => router.post('/account/gift-cards/check', { code })}
                        className="rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white"
                    >
                        Check
                    </button>
                </div>
                {checkedCard && (
                    <p className="mt-3 text-sm text-[var(--color-muted)]">
                        {checkedCard.found
                            ? `Balance ${formatMoney(checkedCard.balance_cents ?? 0, checkedCard.currency ?? 'USD')} · ${checkedCard.status}${checkedCard.expires_at ? ` · expires ${formatDateShort(checkedCard.expires_at)}` : ''}`
                            : 'That code was not found.'}
                    </p>
                )}
            </div>

            {giftCards.length > 0 && (
                <div className="mt-6 rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="border-b border-[var(--color-line)] px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">Your gift cards</h2>
                    </div>
                    <ul>
                        {giftCards.map((card) => (
                            <li
                                key={card.id}
                                className="flex flex-wrap items-center justify-between gap-4 border-t border-[var(--color-line)] px-6 py-4 first:border-t-0"
                            >
                                <div>
                                    <p className="font-mono text-sm font-medium text-[var(--color-ink)]">{card.code}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                        {card.purchased_by_you
                                            ? `Sent to ${card.recipient_email ?? 'you'}`
                                            : 'Received'}{' '}
                                        · {card.status}
                                        {card.expires_at ? ` · expires ${formatDateShort(card.expires_at)}` : ''}
                                        {card.deliver_at && !card.delivered_at
                                            ? ` · delivers ${formatDateShort(card.deliver_at)}`
                                            : ''}
                                    </p>
                                </div>
                                <p className="text-sm">
                                    {formatMoney(card.balance_cents, card.currency)}
                                    <span className="text-[var(--color-muted)]">
                                        {' '}
                                        of {formatMoney(card.initial_amount_cents, card.currency)}
                                    </span>
                                </p>
                            </li>
                        ))}
                    </ul>
                </div>
            )}
        </>
    );
}
