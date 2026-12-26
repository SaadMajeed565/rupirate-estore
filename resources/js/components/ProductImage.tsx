import { useState } from 'react';

/**
 * Product imagery with a designed fallback: when a product has no image
 * (or the URL fails to load), show the product initial on the sand token
 * instead of a broken-image alt block.
 */
export function ProductImage({
    src,
    alt,
    className = '',
    eager = false,
    compact = false,
}: {
    src?: string | null;
    alt: string;
    className?: string;
    eager?: boolean;
    compact?: boolean;
}) {
    const [failedSrc, setFailedSrc] = useState<string | null>(null);
    const failed = !!src && failedSrc === src;
    const initial = alt.trim().charAt(0).toUpperCase() || 'R';

    if (!src || failed) {
        return (
            <div
                role="img"
                aria-label={alt}
                className={`flex items-center justify-center bg-[var(--color-sand)] ${className}`}
            >
                {compact ? (
                    <span className="font-serif text-lg text-[var(--color-muted)]">{initial}</span>
                ) : (
                    <span className="flex h-12 w-12 items-center justify-center rounded-full border border-[var(--color-line)] bg-[var(--color-paper)] font-serif text-2xl text-[var(--color-moss)]">
                        {initial}
                    </span>
                )}
            </div>
        );
    }

    return (
        <img
            src={src}
            alt={alt}
            className={className}
            loading={eager ? 'eager' : 'lazy'}
            onError={() => setFailedSrc(src ?? null)}
        />
    );
}
