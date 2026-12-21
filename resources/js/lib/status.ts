import type { BadgeTone } from '../components/admin/StatusBadge';

export function orderStatusTone(status: string): BadgeTone {
    switch (status) {
        case 'pending':
            return 'amber';
        case 'processing':
            return 'sky';
        case 'shipped':
            return 'indigo';
        case 'delivered':
            return 'moss';
        case 'cancelled':
            return 'clay';
        default:
            return 'slate';
    }
}

export function paymentStatusTone(status: string): BadgeTone {
    switch (status) {
        case 'paid':
            return 'moss';
        case 'unpaid':
            return 'amber';
        case 'failed':
            return 'clay';
        default:
            return 'slate';
    }
}
