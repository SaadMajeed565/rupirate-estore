import { Link, usePage } from '@inertiajs/react';
import { ShoppingBag, Truck, UserRound } from 'lucide-react';
import type { PropsWithChildren } from 'react';
import { formatMoney } from '../lib/money';
import type { SharedProps } from '../types';

export default function StoreLayout({ children }: PropsWithChildren) {
    const { name, cart, status, currency, freeShippingOverCents } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-[var(--color-paper)] text-[var(--color-ink)]">
            <div className="border-b border-[var(--color-line)] bg-[#f6f3ee]/90 backdrop-blur">
                <div className="mx-auto flex max-w-7xl items-center justify-between px-5 py-3 text-[11px] tracking-[0.22em] text-[var(--color-muted)] uppercase sm:px-8">
                    <p className="inline-flex items-center gap-1.5">
                        <Truck size={14} strokeWidth={1.7} className="text-[var(--color-moss)]" />
                        Free shipping on orders over {formatMoney(freeShippingOverCents, currency)}
                    </p>
                    <p className="hidden sm:block">Built with Laravel Rust + Rupirate</p>
                </div>
            </div>

            <header className="sticky top-0 z-30 border-b border-[var(--color-line)]/80 bg-[var(--color-paper)]/92 backdrop-blur">
                <div className="mx-auto flex max-w-7xl items-center justify-between gap-6 px-5 py-5 sm:px-8">
                    <Link href="/" className="group flex items-baseline gap-2">
                        <span className="font-serif text-2xl tracking-tight text-[var(--color-ink)] sm:text-3xl">
                            {name}
                        </span>
                        <span className="hidden text-[10px] tracking-[0.28em] text-[var(--color-muted)] uppercase sm:inline">
                            marketplace
                        </span>
                    </Link>

                    <nav className="hidden items-center gap-8 text-sm text-[var(--color-muted)] md:flex">
                        <Link href="/" className="transition hover:text-[var(--color-ink)]">
                            Home
                        </Link>
                        <Link href="/products" className="transition hover:text-[var(--color-ink)]">
                            Shop
                        </Link>
                        <Link href="/about" className="transition hover:text-[var(--color-ink)]">
                            About
                        </Link>
                        <Link href="/contact" className="transition hover:text-[var(--color-ink)]">
                            Contact
                        </Link>
                    </nav>

                    <div className="flex items-center gap-3">
                        <Link
                            href="/account"
                            className="hidden items-center gap-1.5 text-sm text-[var(--color-muted)] transition hover:text-[var(--color-ink)] sm:inline-flex"
                        >
                            <UserRound size={15} strokeWidth={1.7} />
                            Account
                        </Link>
                        <Link
                            href="/cart"
                            className="inline-flex items-center gap-2 rounded-full border border-[var(--color-line)] px-4 py-2 text-sm transition hover:border-[var(--color-ink)] hover:bg-white"
                        >
                            <ShoppingBag size={15} strokeWidth={1.7} />
                            <span>Cart</span>
                            <span className="inline-flex min-w-5 items-center justify-center rounded-full bg-[var(--color-moss)] px-1.5 py-0.5 text-[10px] font-medium text-white">
                                {cart.count}
                            </span>
                        </Link>
                    </div>
                </div>
            </header>

            {status && (
                <div className="border-b border-[#d7e8e2] bg-[#eef7f4]">
                    <div className="mx-auto max-w-7xl px-5 py-3 text-sm text-[#1f5f4f] sm:px-8">{status}</div>
                </div>
            )}

            <main>{children}</main>

            <footer className="mt-20 border-t border-[var(--color-line)] bg-[#f4f0ea]">
                <div className="mx-auto grid max-w-7xl gap-10 px-5 py-14 sm:px-8 md:grid-cols-4">
                    <div className="md:col-span-2">
                        <p className="font-serif text-3xl tracking-tight">{name}</p>
                        <p className="mt-4 max-w-md text-sm leading-7 text-[var(--color-muted)]">
                            A modern commerce experience built on Laravel Rust. Fast by nature, designed with care, and
                            ready for real storefronts.
                        </p>
                    </div>
                    <div>
                        <p className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">Shop</p>
                        <ul className="mt-4 space-y-3 text-sm text-[var(--color-muted)]">
                            <li>
                                <Link href="/products" className="hover:text-[var(--color-ink)]">
                                    All products
                                </Link>
                            </li>
                            <li>
                                <Link href="/cart" className="hover:text-[var(--color-ink)]">
                                    Cart
                                </Link>
                            </li>
                            <li>
                                <Link href="/checkout" className="hover:text-[var(--color-ink)]">
                                    Checkout
                                </Link>
                            </li>
                        </ul>
                    </div>
                    <div>
                        <p className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">
                            Platform
                        </p>
                        <ul className="mt-4 space-y-3 text-sm text-[var(--color-muted)]">
                            <li>
                                <span>Laravel Rust</span>
                            </li>
                            <li>
                                <span>Rupirate Cashier</span>
                            </li>
                            <li>
                                <span>Rupirate Sanctum</span>
                            </li>
                            <li>
                                <span>Rupirate Socialite</span>
                            </li>
                        </ul>
                    </div>
                </div>
                <div className="border-t border-[var(--color-line)] px-5 py-5 text-center text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase sm:px-8">
                    © {new Date().getFullYear()} {name}. All rights reserved.
                </div>
            </footer>
        </div>
    );
}
