#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct CheckoutSessionPaymentMethodOptions {
    pub acss_debit: Option<stripe_checkout::CheckoutAcssDebitPaymentMethodOptions>,
    pub affirm: Option<stripe_checkout::CheckoutAffirmPaymentMethodOptions>,
    pub afterpay_clearpay: Option<stripe_checkout::CheckoutAfterpayClearpayPaymentMethodOptions>,
    pub alipay: Option<stripe_checkout::CheckoutAlipayPaymentMethodOptions>,
    pub alma: Option<stripe_checkout::CheckoutAlmaPaymentMethodOptions>,
    pub amazon_pay: Option<stripe_checkout::CheckoutAmazonPayPaymentMethodOptions>,
    pub au_becs_debit: Option<stripe_checkout::CheckoutAuBecsDebitPaymentMethodOptions>,
    pub bacs_debit: Option<stripe_checkout::CheckoutBacsDebitPaymentMethodOptions>,
    pub bancontact: Option<stripe_checkout::CheckoutBancontactPaymentMethodOptions>,
    pub billie: Option<stripe_checkout::CheckoutBilliePaymentMethodOptions>,
    pub boleto: Option<stripe_checkout::CheckoutBoletoPaymentMethodOptions>,
    pub card: Option<stripe_checkout::CheckoutCardPaymentMethodOptions>,
    pub cashapp: Option<stripe_checkout::CheckoutCashappPaymentMethodOptions>,
    pub customer_balance: Option<stripe_checkout::CheckoutCustomerBalancePaymentMethodOptions>,
    pub eps: Option<stripe_checkout::CheckoutEpsPaymentMethodOptions>,
    pub fpx: Option<stripe_checkout::CheckoutFpxPaymentMethodOptions>,
    pub giropay: Option<stripe_checkout::CheckoutGiropayPaymentMethodOptions>,
    pub grabpay: Option<stripe_checkout::CheckoutGrabPayPaymentMethodOptions>,
    pub ideal: Option<stripe_checkout::CheckoutIdealPaymentMethodOptions>,
    pub kakao_pay: Option<stripe_checkout::CheckoutKakaoPayPaymentMethodOptions>,
    pub klarna: Option<stripe_checkout::CheckoutKlarnaPaymentMethodOptions>,
    pub konbini: Option<stripe_checkout::CheckoutKonbiniPaymentMethodOptions>,
    pub kr_card: Option<stripe_checkout::CheckoutKrCardPaymentMethodOptions>,
    pub link: Option<stripe_checkout::CheckoutLinkPaymentMethodOptions>,
    pub mobilepay: Option<stripe_checkout::CheckoutMobilepayPaymentMethodOptions>,
    pub multibanco: Option<stripe_checkout::CheckoutMultibancoPaymentMethodOptions>,
    pub naver_pay: Option<stripe_checkout::CheckoutNaverPayPaymentMethodOptions>,
    pub oxxo: Option<stripe_checkout::CheckoutOxxoPaymentMethodOptions>,
    pub p24: Option<stripe_checkout::CheckoutP24PaymentMethodOptions>,
    pub payco: Option<stripe_checkout::CheckoutPaycoPaymentMethodOptions>,
    pub paynow: Option<stripe_checkout::CheckoutPaynowPaymentMethodOptions>,
    pub paypal: Option<stripe_checkout::CheckoutPaypalPaymentMethodOptions>,
    pub payto: Option<stripe_checkout::CheckoutPaytoPaymentMethodOptions>,
    pub pix: Option<stripe_checkout::CheckoutPixPaymentMethodOptions>,
    pub revolut_pay: Option<stripe_checkout::CheckoutRevolutPayPaymentMethodOptions>,
    pub samsung_pay: Option<stripe_checkout::CheckoutSamsungPayPaymentMethodOptions>,
    pub satispay: Option<stripe_checkout::CheckoutSatispayPaymentMethodOptions>,
    pub scalapay: Option<stripe_checkout::CheckoutScalapayPaymentMethodOptions>,
    pub sepa_debit: Option<stripe_checkout::CheckoutSepaDebitPaymentMethodOptions>,
    pub sequra: Option<stripe_checkout::CheckoutSequraPaymentMethodOptions>,
    pub sofort: Option<stripe_checkout::CheckoutSofortPaymentMethodOptions>,
    pub sunbit: Option<stripe_checkout::CheckoutSunbitPaymentMethodOptions>,
    pub swish: Option<stripe_checkout::CheckoutSwishPaymentMethodOptions>,
    pub twint: Option<stripe_checkout::CheckoutTwintPaymentMethodOptions>,
    pub upi: Option<stripe_checkout::CheckoutUpiPaymentMethodOptions>,
    pub us_bank_account: Option<stripe_checkout::CheckoutUsBankAccountPaymentMethodOptions>,
    pub wechat_pay: Option<stripe_checkout::CheckoutWechatPayPaymentMethodOptions>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CheckoutSessionPaymentMethodOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CheckoutSessionPaymentMethodOptions").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct CheckoutSessionPaymentMethodOptionsBuilder {
    acss_debit: Option<Option<stripe_checkout::CheckoutAcssDebitPaymentMethodOptions>>,
    affirm: Option<Option<stripe_checkout::CheckoutAffirmPaymentMethodOptions>>,
    afterpay_clearpay:
        Option<Option<stripe_checkout::CheckoutAfterpayClearpayPaymentMethodOptions>>,
    alipay: Option<Option<stripe_checkout::CheckoutAlipayPaymentMethodOptions>>,
    alma: Option<Option<stripe_checkout::CheckoutAlmaPaymentMethodOptions>>,
    amazon_pay: Option<Option<stripe_checkout::CheckoutAmazonPayPaymentMethodOptions>>,
    au_becs_debit: Option<Option<stripe_checkout::CheckoutAuBecsDebitPaymentMethodOptions>>,
    bacs_debit: Option<Option<stripe_checkout::CheckoutBacsDebitPaymentMethodOptions>>,
    bancontact: Option<Option<stripe_checkout::CheckoutBancontactPaymentMethodOptions>>,
    billie: Option<Option<stripe_checkout::CheckoutBilliePaymentMethodOptions>>,
    boleto: Option<Option<stripe_checkout::CheckoutBoletoPaymentMethodOptions>>,
    card: Option<Option<stripe_checkout::CheckoutCardPaymentMethodOptions>>,
    cashapp: Option<Option<stripe_checkout::CheckoutCashappPaymentMethodOptions>>,
    customer_balance: Option<Option<stripe_checkout::CheckoutCustomerBalancePaymentMethodOptions>>,
    eps: Option<Option<stripe_checkout::CheckoutEpsPaymentMethodOptions>>,
    fpx: Option<Option<stripe_checkout::CheckoutFpxPaymentMethodOptions>>,
    giropay: Option<Option<stripe_checkout::CheckoutGiropayPaymentMethodOptions>>,
    grabpay: Option<Option<stripe_checkout::CheckoutGrabPayPaymentMethodOptions>>,
    ideal: Option<Option<stripe_checkout::CheckoutIdealPaymentMethodOptions>>,
    kakao_pay: Option<Option<stripe_checkout::CheckoutKakaoPayPaymentMethodOptions>>,
    klarna: Option<Option<stripe_checkout::CheckoutKlarnaPaymentMethodOptions>>,
    konbini: Option<Option<stripe_checkout::CheckoutKonbiniPaymentMethodOptions>>,
    kr_card: Option<Option<stripe_checkout::CheckoutKrCardPaymentMethodOptions>>,
    link: Option<Option<stripe_checkout::CheckoutLinkPaymentMethodOptions>>,
    mobilepay: Option<Option<stripe_checkout::CheckoutMobilepayPaymentMethodOptions>>,
    multibanco: Option<Option<stripe_checkout::CheckoutMultibancoPaymentMethodOptions>>,
    naver_pay: Option<Option<stripe_checkout::CheckoutNaverPayPaymentMethodOptions>>,
    oxxo: Option<Option<stripe_checkout::CheckoutOxxoPaymentMethodOptions>>,
    p24: Option<Option<stripe_checkout::CheckoutP24PaymentMethodOptions>>,
    payco: Option<Option<stripe_checkout::CheckoutPaycoPaymentMethodOptions>>,
    paynow: Option<Option<stripe_checkout::CheckoutPaynowPaymentMethodOptions>>,
    paypal: Option<Option<stripe_checkout::CheckoutPaypalPaymentMethodOptions>>,
    payto: Option<Option<stripe_checkout::CheckoutPaytoPaymentMethodOptions>>,
    pix: Option<Option<stripe_checkout::CheckoutPixPaymentMethodOptions>>,
    revolut_pay: Option<Option<stripe_checkout::CheckoutRevolutPayPaymentMethodOptions>>,
    samsung_pay: Option<Option<stripe_checkout::CheckoutSamsungPayPaymentMethodOptions>>,
    satispay: Option<Option<stripe_checkout::CheckoutSatispayPaymentMethodOptions>>,
    scalapay: Option<Option<stripe_checkout::CheckoutScalapayPaymentMethodOptions>>,
    sepa_debit: Option<Option<stripe_checkout::CheckoutSepaDebitPaymentMethodOptions>>,
    sequra: Option<Option<stripe_checkout::CheckoutSequraPaymentMethodOptions>>,
    sofort: Option<Option<stripe_checkout::CheckoutSofortPaymentMethodOptions>>,
    sunbit: Option<Option<stripe_checkout::CheckoutSunbitPaymentMethodOptions>>,
    swish: Option<Option<stripe_checkout::CheckoutSwishPaymentMethodOptions>>,
    twint: Option<Option<stripe_checkout::CheckoutTwintPaymentMethodOptions>>,
    upi: Option<Option<stripe_checkout::CheckoutUpiPaymentMethodOptions>>,
    us_bank_account: Option<Option<stripe_checkout::CheckoutUsBankAccountPaymentMethodOptions>>,
    wechat_pay: Option<Option<stripe_checkout::CheckoutWechatPayPaymentMethodOptions>>,
}

#[allow(
    unused_variables,
    irrefutable_let_patterns,
    clippy::let_unit_value,
    clippy::match_single_binding,
    clippy::single_match
)]
const _: () = {
    use miniserde::de::{Map, Visitor};
    use miniserde::json::Value;
    use miniserde::{Deserialize, Result, make_place};
    use stripe_types::MapBuilder;
    use stripe_types::miniserde_helpers::FromValueOpt;

    make_place!(Place);

    impl Deserialize for CheckoutSessionPaymentMethodOptions {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<CheckoutSessionPaymentMethodOptions>,
        builder: CheckoutSessionPaymentMethodOptionsBuilder,
    }

    impl Visitor for Place<CheckoutSessionPaymentMethodOptions> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: CheckoutSessionPaymentMethodOptionsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for CheckoutSessionPaymentMethodOptionsBuilder {
        type Out = CheckoutSessionPaymentMethodOptions;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "acss_debit" => Deserialize::begin(&mut self.acss_debit),
                "affirm" => Deserialize::begin(&mut self.affirm),
                "afterpay_clearpay" => Deserialize::begin(&mut self.afterpay_clearpay),
                "alipay" => Deserialize::begin(&mut self.alipay),
                "alma" => Deserialize::begin(&mut self.alma),
                "amazon_pay" => Deserialize::begin(&mut self.amazon_pay),
                "au_becs_debit" => Deserialize::begin(&mut self.au_becs_debit),
                "bacs_debit" => Deserialize::begin(&mut self.bacs_debit),
                "bancontact" => Deserialize::begin(&mut self.bancontact),
                "billie" => Deserialize::begin(&mut self.billie),
                "boleto" => Deserialize::begin(&mut self.boleto),
                "card" => Deserialize::begin(&mut self.card),
                "cashapp" => Deserialize::begin(&mut self.cashapp),
                "customer_balance" => Deserialize::begin(&mut self.customer_balance),
                "eps" => Deserialize::begin(&mut self.eps),
                "fpx" => Deserialize::begin(&mut self.fpx),
                "giropay" => Deserialize::begin(&mut self.giropay),
                "grabpay" => Deserialize::begin(&mut self.grabpay),
                "ideal" => Deserialize::begin(&mut self.ideal),
                "kakao_pay" => Deserialize::begin(&mut self.kakao_pay),
                "klarna" => Deserialize::begin(&mut self.klarna),
                "konbini" => Deserialize::begin(&mut self.konbini),
                "kr_card" => Deserialize::begin(&mut self.kr_card),
                "link" => Deserialize::begin(&mut self.link),
                "mobilepay" => Deserialize::begin(&mut self.mobilepay),
                "multibanco" => Deserialize::begin(&mut self.multibanco),
                "naver_pay" => Deserialize::begin(&mut self.naver_pay),
                "oxxo" => Deserialize::begin(&mut self.oxxo),
                "p24" => Deserialize::begin(&mut self.p24),
                "payco" => Deserialize::begin(&mut self.payco),
                "paynow" => Deserialize::begin(&mut self.paynow),
                "paypal" => Deserialize::begin(&mut self.paypal),
                "payto" => Deserialize::begin(&mut self.payto),
                "pix" => Deserialize::begin(&mut self.pix),
                "revolut_pay" => Deserialize::begin(&mut self.revolut_pay),
                "samsung_pay" => Deserialize::begin(&mut self.samsung_pay),
                "satispay" => Deserialize::begin(&mut self.satispay),
                "scalapay" => Deserialize::begin(&mut self.scalapay),
                "sepa_debit" => Deserialize::begin(&mut self.sepa_debit),
                "sequra" => Deserialize::begin(&mut self.sequra),
                "sofort" => Deserialize::begin(&mut self.sofort),
                "sunbit" => Deserialize::begin(&mut self.sunbit),
                "swish" => Deserialize::begin(&mut self.swish),
                "twint" => Deserialize::begin(&mut self.twint),
                "upi" => Deserialize::begin(&mut self.upi),
                "us_bank_account" => Deserialize::begin(&mut self.us_bank_account),
                "wechat_pay" => Deserialize::begin(&mut self.wechat_pay),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                acss_debit: Some(None),
                affirm: Some(None),
                afterpay_clearpay: Some(None),
                alipay: Some(None),
                alma: Some(None),
                amazon_pay: Some(None),
                au_becs_debit: Some(None),
                bacs_debit: Some(None),
                bancontact: Some(None),
                billie: Some(None),
                boleto: Some(None),
                card: Some(None),
                cashapp: Some(None),
                customer_balance: Some(None),
                eps: Some(None),
                fpx: Some(None),
                giropay: Some(None),
                grabpay: Some(None),
                ideal: Some(None),
                kakao_pay: Some(None),
                klarna: Some(None),
                konbini: Some(None),
                kr_card: Some(None),
                link: Some(None),
                mobilepay: Some(None),
                multibanco: Some(None),
                naver_pay: Some(None),
                oxxo: Some(None),
                p24: Some(None),
                payco: Some(None),
                paynow: Some(None),
                paypal: Some(None),
                payto: Some(None),
                pix: Some(None),
                revolut_pay: Some(None),
                samsung_pay: Some(None),
                satispay: Some(None),
                scalapay: Some(None),
                sepa_debit: Some(None),
                sequra: Some(None),
                sofort: Some(None),
                sunbit: Some(None),
                swish: Some(None),
                twint: Some(None),
                upi: Some(None),
                us_bank_account: Some(None),
                wechat_pay: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    acss_debit: Some(acss_debit),
                    affirm: Some(affirm),
                    afterpay_clearpay: Some(afterpay_clearpay),
                    alipay: Some(alipay),
                    alma: Some(alma),
                    amazon_pay: Some(amazon_pay),
                    au_becs_debit: Some(au_becs_debit),
                    bacs_debit: Some(bacs_debit),
                    bancontact: Some(bancontact),
                    billie: Some(billie),
                    boleto: Some(boleto),
                    card: Some(card),
                    cashapp: Some(cashapp),
                    customer_balance: Some(customer_balance),
                    eps: Some(eps),
                    fpx: Some(fpx),
                    giropay: Some(giropay),
                    grabpay: Some(grabpay),
                    ideal: Some(ideal),
                    kakao_pay: Some(kakao_pay),
                    klarna: Some(klarna),
                    konbini: Some(konbini),
                    kr_card: Some(kr_card),
                    link: Some(link),
                    mobilepay: Some(mobilepay),
                    multibanco: Some(multibanco),
                    naver_pay: Some(naver_pay),
                    oxxo: Some(oxxo),
                    p24: Some(p24),
                    payco: Some(payco),
                    paynow: Some(paynow),
                    paypal: Some(paypal),
                    payto: Some(payto),
                    pix: Some(pix),
                    revolut_pay: Some(revolut_pay),
                    samsung_pay: Some(samsung_pay),
                    satispay: Some(satispay),
                    scalapay: Some(scalapay),
                    sepa_debit: Some(sepa_debit),
                    sequra: Some(sequra),
                    sofort: Some(sofort),
                    sunbit: Some(sunbit),
                    swish: Some(swish),
                    twint: Some(twint),
                    upi: Some(upi),
                    us_bank_account: Some(us_bank_account),
                    wechat_pay: Some(wechat_pay),
                } => Some(Self::Out {
                    acss_debit,
                    affirm,
                    afterpay_clearpay,
                    alipay,
                    alma,
                    amazon_pay,
                    au_becs_debit,
                    bacs_debit,
                    bancontact,
                    billie,
                    boleto,
                    card,
                    cashapp,
                    customer_balance,
                    eps,
                    fpx,
                    giropay,
                    grabpay,
                    ideal,
                    kakao_pay,
                    klarna,
                    konbini,
                    kr_card,
                    link,
                    mobilepay,
                    multibanco,
                    naver_pay,
                    oxxo,
                    p24,
                    payco,
                    paynow,
                    paypal,
                    payto,
                    pix,
                    revolut_pay,
                    samsung_pay,
                    satispay,
                    scalapay,
                    sepa_debit,
                    sequra,
                    sofort,
                    sunbit,
                    swish,
                    twint,
                    upi,
                    us_bank_account,
                    wechat_pay,
                }),
                builder => {
                    *self = builder;
                    None
                }
            }
        }
    }

    impl Map for Builder<'_> {
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            self.builder.key(k)
        }

        fn finish(&mut self) -> Result<()> {
            *self.out = Some(self.builder.take_out().ok_or(miniserde::Error)?);
            Ok(())
        }
    }

    impl FromValueOpt for CheckoutSessionPaymentMethodOptions {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
