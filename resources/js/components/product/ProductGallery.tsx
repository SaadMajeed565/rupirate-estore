import { ProductImage as ProductImageView } from '../ProductImage';
import type { Product } from '../../types';

export function ProductGallery({ gallery, product }: { gallery: string[]; product: Product }) {
    return (
        <div>
            <div className="overflow-hidden rounded-[2px] bg-sand">
                <ProductImageView
                    src={gallery[0]}
                    alt={product.name}
                    className="aspect-[4/5] w-full object-cover"
                    eager
                />
            </div>
            {gallery.length > 1 && (
                <div className="mt-3 grid grid-cols-4 gap-3">
                    {gallery.map((url) => (
                        <div key={url} className="overflow-hidden rounded-[2px] bg-sand">
                            <ProductImageView
                                src={url}
                                alt={product.name}
                                className="aspect-square w-full object-cover"
                            />
                        </div>
                    ))}
                </div>
            )}
        </div>
    );
}
