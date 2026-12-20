# Cap table, instruments and runway

Working detail for the `entrepreneurship-fundraising` skill. Numbers are illustrative; they were produced by the script in section 3. Instrument mechanics vary by document version, so always recompute from the signed documents and confirm with counsel.

## 1. Worked cap table: post-money convertible, then a priced round

Starting point: founders 8,000,000 common shares; option pool 1,000,000 (granted plus reserved).

**Seed**: a 1,000,000 investment in a post-money simple agreement for future equity with a 10,000,000 post-money valuation cap, no discount. Holder ownership at conversion is about 1,000,000 / 10,000,000 = 10% of the company capitalisation as defined in the instrument (here: founders, pool and converting instruments, excluding the new money and any pool increase made in the priced round). Conversion shares = 1,000,000; conversion price = 1.00.

**Series A**: 5,000,000 new money at a 20,000,000 pre-money valuation (post-money 25,000,000, so the new investor holds 20%). The term sheet requires the unallocated pool to be topped up so the total pool equals 10% of post-money, with the increase counted inside the pre-money.

Solving: let P be pre-money fully diluted shares. New investor shares = 0.25P, post-money shares = 1.25P, required pool = 0.125P. P = 8,000,000 + 1,000,000 + 1,000,000 + (0.125P - 1,000,000), so P = 10,285,714.

| Holder | Shares | Ownership post |
|---|---|---|
| Founders | 8,000,000 | 62.22% |
| Option pool (incl. top-up 285,714) | 1,285,714 | 10.00% |
| Seed convertible (converted) | 1,000,000 | 7.78% |
| Series A | 2,571,429 | 20.00% |
| **Total** | **12,857,143** | **100%** |

Series A price per share = 20,000,000 / 10,285,714 = 1.9444. Founders went from 88.9% before the seed (8 of 9 million) to 62.2%; the pool top-up alone cost them about 1.8 points (64.0% without it). Rounding of fractional shares follows the documents, which is why the waterfall below differs from exact percentages by a few units.

## 2. Exit waterfall (non-participating preferences)

Assumptions: Series A holds a 1x non-participating preference of 5,000,000; the seed converts into a preferred series with a 1x non-participating preference of 1,000,000; preferences are pari passu; each preferred class takes the greater of its preference or its as-converted share; options treated as exercised shares for simplicity (exercise price ignored).

| Exit value | Series A | Seed | Common (founders + pool) | Series A choice |
|---|---|---|---|---|
| 4,000,000 | 3,333,333 | 666,667 | 0 | preference (pro rata) |
| 15,000,000 | 5,000,000 | 1,000,000 | 9,000,000 | preference |
| 50,000,000 | 10,000,002 | 3,888,889 | 36,111,110 | convert |

Participating preferences, multiples above 1x, cumulative dividends or seniority between series change these results materially; always model the actual terms.

## 3. Verification script

```python
from fractions import Fraction as F
f,pool,safe_amt,cap=8_000_000,1_000_000,1_000_000,10_000_000
safe=round((f+pool)*F(safe_amt,cap)/(1-F(safe_amt,cap)))
pre,new_money=20_000_000,5_000_000
own=F(new_money,pre+new_money); pool_t=F(1,10)
Pe=(f+pool+safe-pool)/(1-pool_t*(1+own/(1-own)))
P=round(Pe); topup=round(pool_t*Pe*(1+own/(1-own)))-pool
newA=round(Pe*own/(1-own)); tot=P+newA
print(safe,P,topup,round(pre/P,4),newA,tot)
print({k:round(100*v/tot,2) for k,v in dict(founders=f,pool=pool+topup,safe=safe,A=newA).items()})
def waterfall(x):
    pref={'A':5_000_000,'S':1_000_000}; sh={'A':newA,'S':safe,'C':f+pool+topup}
    conv=set()
    for _ in range(5):
        for k in pref:
            res={}
            for c in (conv|{k},conv-{k}):
                p=sum(pref[j] for j in pref if j not in c); avail=max(x-p,0)
                paid={j:min(pref[j],x*pref[j]/p) if p else 0 for j in pref if j not in c}
                csh=sh['C']+sum(sh[j] for j in c)
                for j in c: paid[j]=avail*sh[j]/csh
                res[k in c]=paid[k]
            conv=conv|{k} if res[True]>res[False] else conv-{k}
    p=sum(pref[j] for j in pref if j not in conv); avail=max(x-p,0)
    csh=sh['C']+sum(sh[j] for j in conv)
    out={j:(avail*sh[j]/csh if j in conv else min(pref[j],x*pref[j]/p)) for j in pref}
    out['C']=avail*sh['C']/csh; return {k:round(v) for k,v in out.items()},sorted(conv)
for x in (4e6,15e6,50e6): print(int(x),waterfall(x))
cash,m=2_400_000,0
while cash>=0:
    m+=1; cash-=180_000 if m<=6 else 210_000
print('cash runs out in month',m)
cac,arpa,gm,churn=1200,100,0.8,0.025
print('payback',cac/(arpa*gm),'LTV',arpa*gm/churn,'LTV/CAC',round(arpa*gm/churn/cac,2))
```

Expected output:
```
1000000 10285714 285714 1.9444 2571429 12857143
{'founders': 62.22, 'pool': 10.0, 'safe': 7.78, 'A': 20.0}
4000000 ({'A': 3333333, 'S': 666667, 'C': 0}, [])
15000000 ({'A': 5000000, 'S': 1000000, 'C': 9000000}, [])
50000000 ({'A': 10000002, 'S': 3888889, 'C': 36111110}, ['A', 'S'])
cash runs out in month 13
payback 15.0 LTV 3200.0 LTV/CAC 2.67
```

At the 50,000,000 exit both preferred classes convert, which is why the seed receives its as-converted 7.78% rather than its 1,000,000 preference.

## 4. Runway and burn

- Net burn = cash out - cash in from operations, per month; use a dated, driver-based forecast, not last month's figure.
- Runway (months) = (cash - minimum buffer) / forecast net burn, computed month by month when burn changes.
- Example: cash 2,400,000; burn 180,000 a month for six months, then 210,000 after hiring. Cash lasts 12 full months and runs out in month 13. Keeping a 300,000 buffer cuts usable runway to about 10.9 months, so a process of 3-6 months needs to start within about 5-7 months.

## 5. Unit economics

| Metric | Formula | Example |
|---|---|---|
| Gross margin per account per month | revenue per account x gross margin % | 100 x 80% = 80 |
| CAC payback (months) | CAC / monthly gross margin per account | 1,200 / 80 = 15 |
| Simple LTV | monthly gross margin per account / monthly churn | 80 / 2.5% = 3,200 |
| LTV / CAC | LTV / CAC | 2.67 |

Use cohort retention curves rather than a single churn rate when data allows; include all sales and marketing cost in CAC; separate paid and organic channels.

## 6. Instrument comparison

| Instrument | Pros | Cons / watch |
|---|---|---|
| Priced equity (preferred) | Clear ownership; governance set | Higher legal cost, slower; preference terms |
| Post-money convertible with cap | Fast, cheap, ownership predictable for holder | Dilution stacks on existing holders; no governance rights by default |
| Pre-money convertible / note | Familiar; note has creditor protection | Dilution harder to predict; note maturity and interest |
| Revenue-based finance / venture debt | Limited dilution | Repayment burden, covenants, warrants |
| Grants / non-dilutive | No dilution | Restricted use, reporting, slow |
| Crowdfunding or community offerings | Brand and community | Disclosure, limits, many small holders |

## 7. Data room index

1. Corporate: formation documents, registers, board and shareholder minutes, cap table and option ledger, prior financing documents.
2. Financial: historical statements, management accounts, model, KPIs with definitions, bank statements, tax filings.
3. Commercial: customer contracts (top customers), pipeline, pricing, retention cohorts, market evidence.
4. Product and technology: architecture overview, roadmap, security posture, open-source policy, intellectual property assignments.
5. People: organisation chart, key employment and contractor agreements, equity grants, policies.
6. Legal and compliance: material contracts, litigation, licences, privacy notices and data processing agreements.

Grant access by investor stage; watermark and log; redact personal data not needed for diligence.

## 8. Offering-rule examples (jurisdiction-specific; confirm locally)

Freshness: thresholds and forms change; last reviewed 2026-12.

- United States private placements: one common exemption allows an unlimited amount from accredited investors plus up to 35 non-accredited but financially sophisticated purchasers in any 90-day period, without general solicitation; a sister exemption permits general solicitation if all purchasers are accredited and the issuer takes reasonable steps to verify that status. A notice filing is due within 15 calendar days after the first sale. Regulation crowdfunding caps raises at 5,000,000 in a 12-month period through a registered intermediary, with per-investor limits for non-accredited investors.
- Other jurisdictions have prospectus exemptions based on investor type, number of offerees or offer size, plus financial-promotion restrictions. Check before any outreach, including social media posts about the raise.
