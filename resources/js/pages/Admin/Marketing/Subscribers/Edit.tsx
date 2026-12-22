import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { subscribersResource } from '../../../../components/admin/marketingResources';
import type { NewsletterSubscriber } from '../../../../types';

export default function Edit({ subscriber }: { subscriber: NewsletterSubscriber }) {
    return <MarketingForm resource={subscribersResource} record={subscriber} />;
}
