import { usePage } from '@inertiajs/react';
import { useState } from 'react';

/**
 * Drawer state for small create/edit forms on an index page.
 * `?new=1` opens the create drawer and `?edit=<key>` opens the edit
 * drawer for that row, so old create/edit URLs (which redirect here)
 * still land on the right form.
 */
export function useDrawer<T>(rows: T[], key: (row: T) => string) {
    const page = usePage();
    return useState<'new' | T | null>(() => {
        const params = new URLSearchParams(page.url.split('?')[1] ?? '');
        if (params.has('new')) return 'new';
        const edit = params.get('edit');
        if (edit) return rows.find((row) => key(row) === edit) ?? null;
        return null;
    });
}
