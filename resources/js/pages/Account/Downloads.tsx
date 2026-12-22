import { Head, Link } from '@inertiajs/react';
import AccountLayout from '../../layouts/AccountLayout';
import type { DownloadEntitlement } from '../../types';

type Props = {
    account: { name: string; email: string; role: string };
    downloads: DownloadEntitlement[];
};

export default function AccountDownloads({ downloads }: Props) {
    return (
        <AccountLayout title="My downloads" active="downloads">
            <Head title="My downloads" />
            {downloads.length === 0 ? (
                <div className="rounded-[2px] border border-dashed border-[var(--color-line)] bg-white px-8 py-16 text-center">
                    <p className="font-serif text-3xl tracking-tight">No downloads yet.</p>
                    <p className="mt-3 text-sm leading-7 text-[var(--color-muted)]">
                        Files from downloadable products appear here after payment.
                    </p>
                    <Link
                        href="/products"
                        className="mt-8 inline-flex rounded-full bg-[var(--color-moss)] px-7 py-3.5 text-sm font-medium text-white"
                    >
                        Start shopping
                    </Link>
                </div>
            ) : (
                <div className="rounded-[2px] border border-[var(--color-line)] bg-white">
                    <div className="border-b border-[var(--color-line)] px-6 py-5">
                        <h2 className="font-serif text-2xl tracking-tight">Your files</h2>
                        <p className="mt-1 text-sm text-[var(--color-muted)]">
                            Download access from your orders.
                        </p>
                    </div>
                    <ul>
                        {downloads.map((download) => {
                            const exhausted = download.remaining === 0;
                            return (
                                <li
                                    key={download.id}
                                    className="flex flex-wrap items-center justify-between gap-4 border-t border-[var(--color-line)] px-6 py-4 first:border-t-0"
                                >
                                    <div>
                                        <p className="font-medium text-[var(--color-ink)]">{download.name}</p>
                                        <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                            {download.downloads_limit == null
                                                ? 'Unlimited downloads'
                                                : `${download.remaining ?? 0} of ${download.downloads_limit} downloads remaining`}
                                        </p>
                                    </div>
                                    {exhausted ? (
                                        <span className="rounded-full bg-[#f6e9e6] px-4 py-2 text-sm text-[var(--color-clay)]">
                                            Limit reached
                                        </span>
                                    ) : (
                                        <a
                                            href={download.url}
                                            className="inline-flex rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white"
                                        >
                                            Download
                                        </a>
                                    )}
                                </li>
                            );
                        })}
                    </ul>
                </div>
            )}
        </AccountLayout>
    );
}
