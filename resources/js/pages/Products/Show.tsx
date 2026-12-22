import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { ProductGallery } from '../../components/product/ProductGallery';
import { ProductHeader } from '../../components/product/ProductHeader';
import {
    BookingSlotPicker,
    BundleContents,
    DownloadableContents,
    GiftCardOptions,
    GroupedOptions,
    SubscriptionOptions,
} from '../../components/product/ProductOptions';
import { RelatedRail, UpSellRail } from '../../components/product/ProductRails';
import { ProductReviews } from '../../components/product/ProductReviews';
import type {
    AxisValueState,
    BookingDay,
    BookingSlot,
    ComponentEntry,
    ProductSeller,
    SubscriptionPlan,
    VariantAxis,
} from '../../components/product/productTypes';
import { MobilePurchaseBar, PurchasePanel } from '../../components/product/PurchasePanel';
import { VariantSelector } from '../../components/product/VariantSelector';
import StoreLayout from '../../layouts/StoreLayout';
import type {
    Category,
    Product,
    ProductAttribute,
    ProductImage,
    ProductReview,
    ProductVariant,
    RatingSummary,
    SharedProps,
} from '../../types';

type Props = {
    product: Product;
    category?: Category | null;
    images?: ProductImage[];
    attributes?: ProductAttribute[];
    variants?: ProductVariant[];
    components?: ComponentEntry[];
    downloadNames?: string[];
    availableStock?: number;
    relatedProducts: Product[];
    upSellProducts?: Product[];
    reviews?: ProductReview[];
    rating?: RatingSummary;
    inWishlist?: boolean;
    inCompare?: boolean;
    signedIn?: boolean;
    bookingSlots?: BookingSlot[];
    subscriptionPlans?: SubscriptionPlan[];
    seller?: ProductSeller | null;
};

export default function ProductShow({
    product,
    category,
    images = [],
    attributes = [],
    variants = [],
    components = [],
    downloadNames = [],
    availableStock,
    relatedProducts,
    upSellProducts = [],
    reviews = [],
    rating,
    inWishlist = false,
    inCompare = false,
    signedIn = false,
    bookingSlots = [],
    subscriptionPlans = [],
    seller = null,
}: Props) {
    const { currency, exchangeRate, cookieConsent } = usePage<SharedProps>().props;
    const isConfigurable = product.product_type === 'configurable';
    const isGrouped = product.product_type === 'grouped';
    const isBundle = product.product_type === 'bundle';
    const isVirtual = product.product_type === 'virtual';
    const isDownloadable = product.product_type === 'downloadable';
    const isBooking = product.product_type === 'booking';
    const isGiftCard = product.product_type === 'gift_card';
    const [selectedSlot, setSelectedSlot] = useState<string>('');
    const [selectedPlanId, setSelectedPlanId] = useState<number | null>(null);
    const [giftAmount, setGiftAmount] = useState('50');
    const [giftEmail, setGiftEmail] = useState('');
    const [giftName, setGiftName] = useState('');
    const [giftMessage, setGiftMessage] = useState('');
    const [giftDate, setGiftDate] = useState('');
    const [groupedQuantities, setGroupedQuantities] = useState<Record<number, number>>(() =>
        Object.fromEntries(components.map((component) => [component.product.id, component.quantity])),
    );
    const availableVariants = variants.filter((variant) => variant.is_active !== false);
    const [selectedVariantId, setSelectedVariantId] = useState<number | null>(
        availableVariants.find((variant) => variant.stock > 0)?.id ?? availableVariants[0]?.id ?? null,
    );
    const selectedVariant = availableVariants.find((variant) => variant.id === selectedVariantId) ?? null;
    const form = useForm({ product_id: product.id, variant_id: selectedVariantId, quantity: 1 });
    const reviewForm = useForm({ rating: 5, title: '', body: '' });
    const displayPrice = selectedVariant?.price_cents ?? product.price_cents;
    const displayCompareAt = selectedVariant?.compare_at_price_cents ?? product.compare_at_price_cents;
    const allowsBackorders = product.backorder_policy === 'allow' || product.backorder_policy === 'notify';
    const rawStock = isConfigurable
        ? (selectedVariant?.stock ?? 0)
        : product.product_type === 'bundle'
          ? Math.min(availableStock ?? 0, 999)
          : product.stock;
    const gallery = [selectedVariant?.image_url, product.image_url, ...images.map((i) => i.url)].filter(
        (v, i, a): v is string => Boolean(v) && a.indexOf(v) === i,
    );
    const onSale = !!displayCompareAt && displayCompareAt > displayPrice;

    function selectVariant(variant: ProductVariant) {
        setSelectedVariantId(variant.id);
        form.setData('variant_id', variant.id);
    }

    // Two-axis variant selection from the variant options JSON
    // (e.g. {"color":"sand","size":"m"}); falls back to the flat list
    // when variants carry no structured options.
    const variantOptions = (variant: ProductVariant): Record<string, string> => {
        if (!variant.options) return {};
        try {
            const parsed = JSON.parse(variant.options) as Record<string, unknown>;
            return Object.fromEntries(
                Object.entries(parsed).filter(([, v]) => typeof v === 'string') as [string, string][],
            );
        } catch {
            return {};
        }
    };
    const variantAxes: VariantAxis[] = [];
    for (const variant of availableVariants) {
        for (const [key, value] of Object.entries(variantOptions(variant))) {
            let axis = variantAxes.find((a) => a.key === key);
            if (!axis) {
                axis = { key, label: key.charAt(0).toUpperCase() + key.slice(1), values: [] };
                variantAxes.push(axis);
            }
            if (!axis.values.includes(value)) axis.values.push(value);
        }
    }
    const hasAxes = variantAxes.length > 0 && availableVariants.every((v) => Object.keys(variantOptions(v)).length > 0);
    const selectedOptions = selectedVariant ? variantOptions(selectedVariant) : {};
    const axisValueLabel = (value: string) =>
        value.length <= 2 ? value.toUpperCase() : value.charAt(0).toUpperCase() + value.slice(1);

    function selectAxisValue(axisKey: string, value: string) {
        const wanted = { ...selectedOptions, [axisKey]: value };
        const match =
            availableVariants.find((variant) => {
                const options = variantOptions(variant);
                return Object.entries(wanted).every(([k, v]) => options[k] === v);
            }) ?? availableVariants.find((variant) => variantOptions(variant)[axisKey] === value);
        if (match) selectVariant(match);
    }

    function axisValueState(axisKey: string, value: string): AxisValueState {
        if (selectedOptions[axisKey] === value) return 'selected';
        const wanted = { ...selectedOptions, [axisKey]: value };
        const exists = availableVariants.some((variant) => {
            const options = variantOptions(variant);
            return (
                Object.entries(wanted).every(([k, v]) => options[k] === v) && (variant.stock > 0 || allowsBackorders)
            );
        });
        return exists ? 'available' : 'unavailable';
    }

    // Booking slots grouped by day with human labels.
    const bookingDays: BookingDay[] = [];
    for (const slot of bookingSlots) {
        let day = bookingDays.find((d) => d.date === slot.date);
        if (!day) {
            const parsed = new Date(`${slot.date}T00:00:00`);
            const today = new Date();
            today.setHours(0, 0, 0, 0);
            const diffDays = Math.round((parsed.getTime() - today.getTime()) / 86400000);
            const label =
                diffDays === 0
                    ? 'Today'
                    : diffDays === 1
                      ? 'Tomorrow'
                      : parsed.toLocaleDateString(undefined, { weekday: 'long' });
            day = { date: slot.date, label, slots: [] };
            bookingDays.push(day);
        }
        day.slots.push(slot);
    }
    const selectedSlotLabel = (() => {
        if (!selectedSlot) return null;
        const [date, start] = selectedSlot.split('|');
        const day = bookingDays.find((d) => d.date === date);
        const slot = day?.slots.find((sl) => sl.start_time === start);
        return day && slot ? `${day.label} · ${slot.start_time}–${slot.end_time}` : null;
    })();

    const addDisabled =
        (!isGrouped &&
            rawStock <= 0 &&
            !allowsBackorders &&
            !isVirtual &&
            !isDownloadable &&
            !isBooking &&
            !isGiftCard) ||
        (isConfigurable && !selectedVariant) ||
        (isBooking && !selectedSlot) ||
        form.processing;

    function addToCart() {
        if (isGrouped) {
            router.post('/cart', {
                product_id: product.id,
                quantity: 1,
                components: components.map((component) => ({
                    product_id: component.product.id,
                    quantity: groupedQuantities[component.product.id] ?? 0,
                })),
            });
            return;
        }
        if (isBooking || isGiftCard || selectedPlanId) {
            const [booking_date, booking_start_time] = selectedSlot.split('|');
            router.post('/cart', {
                product_id: product.id,
                variant_id: selectedVariantId,
                quantity: form.data.quantity,
                booking_date: isBooking ? booking_date : null,
                booking_start_time: isBooking ? booking_start_time : null,
                subscription_plan_id: selectedPlanId,
                gift_card_amount_cents: isGiftCard ? Math.round(Number(giftAmount) * 100) : null,
                gift_recipient_email: isGiftCard ? giftEmail : null,
                gift_recipient_name: isGiftCard ? giftName : null,
                gift_message: isGiftCard ? giftMessage : null,
                gift_deliver_date: isGiftCard && giftDate ? giftDate : null,
            });
            return;
        }
        form.post('/cart');
    }

    return (
        <StoreLayout>
            <div className="mx-auto max-w-7xl px-5 py-8 pb-28 sm:px-8 sm:py-10 lg:pb-10">
                <div className="flex items-center gap-2 text-sm text-[var(--color-muted)]">
                    <Link href="/" className="hover:text-[var(--color-ink)]">
                        Home
                    </Link>
                    <span>/</span>
                    <Link href="/products" className="hover:text-[var(--color-ink)]">
                        Shop
                    </Link>
                    {category && (
                        <>
                            <span>/</span>
                            <Link
                                href={`/categories/${encodeURIComponent(category.slug)}`}
                                className="hover:text-[var(--color-ink)]"
                            >
                                {category.name}
                            </Link>
                        </>
                    )}
                    <span>/</span>
                    <span className="text-[var(--color-ink)]">{product.name}</span>
                </div>

                <div className="mt-8 grid gap-10 lg:grid-cols-2 lg:gap-14">
                    <ProductGallery gallery={gallery} product={product} />

                    <div className="lg:py-4">
                        <ProductHeader
                            product={product}
                            category={category}
                            seller={seller}
                            rating={rating}
                            displayPrice={displayPrice}
                            displayCompareAt={displayCompareAt}
                            onSale={onSale}
                            currency={currency}
                            exchangeRate={exchangeRate}
                            isDownloadable={isDownloadable}
                            isVirtual={isVirtual}
                            isGiftCard={isGiftCard}
                            isBooking={isBooking}
                        />

                        {isConfigurable && (
                            <VariantSelector
                                selectedVariant={selectedVariant}
                                availableVariants={availableVariants}
                                hasAxes={hasAxes}
                                variantAxes={variantAxes}
                                selectedOptions={selectedOptions}
                                axisValueLabel={axisValueLabel}
                                axisValueState={axisValueState}
                                selectAxisValue={selectAxisValue}
                                selectVariant={selectVariant}
                                selectedVariantId={selectedVariantId}
                                allowsBackorders={allowsBackorders}
                                currency={currency}
                                exchangeRate={exchangeRate}
                            />
                        )}

                        {isGrouped && (
                            <GroupedOptions
                                components={components}
                                groupedQuantities={groupedQuantities}
                                setGroupedQuantities={setGroupedQuantities}
                                currency={currency}
                                exchangeRate={exchangeRate}
                            />
                        )}

                        {isBundle && components.length > 0 && <BundleContents components={components} />}

                        {isDownloadable && downloadNames.length > 0 && (
                            <DownloadableContents downloadNames={downloadNames} />
                        )}

                        {isBooking && (
                            <BookingSlotPicker
                                bookingDays={bookingDays}
                                selectedSlot={selectedSlot}
                                setSelectedSlot={setSelectedSlot}
                                selectedSlotLabel={selectedSlotLabel}
                            />
                        )}

                        {isGiftCard && (
                            <GiftCardOptions
                                giftAmount={giftAmount}
                                setGiftAmount={setGiftAmount}
                                giftEmail={giftEmail}
                                setGiftEmail={setGiftEmail}
                                giftName={giftName}
                                setGiftName={setGiftName}
                                giftMessage={giftMessage}
                                setGiftMessage={setGiftMessage}
                                giftDate={giftDate}
                                setGiftDate={setGiftDate}
                            />
                        )}

                        {subscriptionPlans.length > 0 && (
                            <SubscriptionOptions
                                subscriptionPlans={subscriptionPlans}
                                selectedPlanId={selectedPlanId}
                                setSelectedPlanId={setSelectedPlanId}
                                displayPrice={displayPrice}
                                currency={currency}
                                exchangeRate={exchangeRate}
                                signedIn={signedIn}
                            />
                        )}

                        <PurchasePanel
                            rawStock={rawStock}
                            allowsBackorders={allowsBackorders}
                            isBooking={isBooking}
                            isGiftCard={isGiftCard}
                            isVirtual={isVirtual}
                            isDownloadable={isDownloadable}
                            isGrouped={isGrouped}
                            addToCart={addToCart}
                            addDisabled={addDisabled}
                            processing={form.processing}
                            signedIn={signedIn}
                            product={product}
                            selectedVariantId={selectedVariantId}
                            inWishlist={inWishlist}
                            inCompare={inCompare}
                            rating={rating}
                            quantity={form.data.quantity}
                            attributes={attributes}
                        />
                    </div>
                </div>
            </div>

            <ProductReviews
                rating={rating}
                reviews={reviews}
                signedIn={signedIn}
                product={product}
                reviewForm={reviewForm}
            />

            {upSellProducts.length > 0 && <UpSellRail products={upSellProducts} />}

            {relatedProducts.length > 0 && <RelatedRail products={relatedProducts} />}
            <MobilePurchaseBar
                selectedVariant={selectedVariant}
                product={product}
                displayPrice={displayPrice}
                displayCompareAt={displayCompareAt}
                onSale={onSale}
                currency={currency}
                exchangeRate={exchangeRate}
                addToCart={addToCart}
                addDisabled={addDisabled}
                processing={form.processing}
                isBooking={isBooking}
                selectedSlot={selectedSlot}
                cookieConsent={cookieConsent}
            />
        </StoreLayout>
    );
}
