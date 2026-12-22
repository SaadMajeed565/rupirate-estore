import type { Product } from '../../types';

export type ComponentEntry = {
    id: number;
    kind: string;
    quantity: number;
    is_required?: boolean;
    product: Product;
};

export type BookingSlot = {
    date: string;
    start_time: string;
    end_time: string;
    capacity: number;
    booked: number;
    remaining: number;
};

export type BookingDay = { date: string; label: string; slots: BookingSlot[] };

export type SubscriptionPlan = {
    id: number;
    name: string;
    interval_label: string;
    trial_days: number;
    discount_basis_points: number;
    price_cents: number;
};

export type ProductSeller = {
    id: number;
    store_name: string;
    slug: string;
    rating_average: number;
    rating_count: number;
};

export type VariantAxis = { key: string; label: string; values: string[] };
export type AxisValueState = 'selected' | 'available' | 'unavailable';
