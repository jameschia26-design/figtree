# Figtree — Singapore payroll rule specification

Status: `spec` (extracted, not implemented).

Source of truth: read-only study of `~/projects/sg-payroll` (Go backend
`backend/internal/{statutory,payroll,leave,bank,ir8a,oed,journal}`) and its
`AGENTS.md` captain-policy notes. Line numbers are omitted on purpose; the
symbol names are exact and stable enough to grep.

Every rule below is tagged:

- **policy** — stated in `sg-payroll/AGENTS.md` as an explicit captain decision.
- **code** — behaviour read from the Go source (whether or not the statute says
  the same thing). Code wins for parity, because Figtree must reproduce the app.
- **unresolved** — the code does something Figtree cannot copy blindly, or the
  app and the statute/CPF Board wording disagree. James must decide.

All amounts are Singapore dollars. Money roundings use JavaScript semantics,
reproduced by `backend/internal/jsnum`:

| Primitive | Definition | Note |
|---|---|---|
| `jsnum.Round(x)` | `Math.round` | ties toward +Inf; `Round(-2.5) = -2` |
| `jsnum.Round2(x)` | `Round(x*100)/100` | the payroll `round2` |
| `floorDollar(n)` | `floor(round2(n) + 1e-9)` | IR8A whole-dollar-down |
| `ceilDollar(n)` | `ceil(round2(n) - 1e-9)` | IR8A whole-dollar-up |
| `jsnum.ToFixed(x,d)` | `Number.toFixed` | exact binary value, half away from zero |

`jsnum.Round` is **not** Go's `math.Round` (away from zero). Figtree must use
half-up-toward-positive-infinity to the cent, or the goldens will not match.

No personal data appears in this file. Every example is synthetic.

---

## 1. CPF

### 1.1 Effective-dated tables

Source: `backend/internal/statutory/rates.go`, `var cpfTables`,
`GetCpfParams(period)`. Newest-first; `GetCpfParams` returns the first entry
whose `EffectiveFrom <= period`, else the oldest. `period` is `YYYY-MM`
(appended `-01`) or `YYYY-MM-DD`; `""` selects the newest entry.

**policy + code**: the tables live in code, effective-dated. A period before
2020-01-01 gets the 2020-01-01 row.

Each entry has `OwCeiling`, `AwAnnualCeiling`, and three 5-band rate sets:

- `Standard` — Citizen, PR year 3+, or any PR who opted into full rates.
- `PrYr1` — PR in the first year (graduated).
- `PrYr2` — PR in the second year (graduated).

Bands are `(MaxAge, Employer, Employee)`; a band applies when
`age <= MaxAge`. The last band is the catch-all.

#### 2026-01-01 — OW ceiling 8000, AW annual ceiling 102000

| Age | Standard ER/EE | PR Yr1 ER/EE | PR Yr2 ER/EE |
|---|---|---|---|
| <= 55 | 17% / 20% | 4% / 5% | 9% / 15% |
| 56–60 | 16% / 18% | 4% / 5% | 9% / 10% |
| 61–65 | 12.5% / 12.5% | 3.5% / 3.5% | 7.5% / 7.5% |
| 66–70 | 9% / 7.5% | 3.5% / 2.5% | 5% / 5% |
| > 70 | 7.5% / 5% | 3.5% / 2.5% | 5% / 2.5% |

#### 2025-01-01 — OW ceiling 7400, AW annual ceiling 102000

| Age | Standard | PR Yr1 | PR Yr2 |
|---|---|---|---|
| <= 55 | 17% / 20% | 4% / 5% | 9% / 15% |
| 56–60 | 15.5% / 17% | 4% / 5% | 8.5% / 9.5% |
| 61–65 | 12% / 11.5% | 3.5% / 3.5% | 7% / 7% |
| 66–70 | 9% / 7.5% | 3.5% / 2.5% | 5% / 5% |
| > 70 | 7.5% / 5% | 3.5% / 2.5% | 5% / 2.5% |

#### 2024-01-01 — OW ceiling 6800, AW annual ceiling 102000

| Age | Standard | PR Yr1 | PR Yr2 |
|---|---|---|---|
| <= 55 | 17% / 20% | 4% / 5% | 9% / 15% |
| 56–60 | 15% / 16% | 4% / 5% | 8% / 9% |
| 61–65 | 11.5% / 10.5% | 3.5% / 3.5% | 6.5% / 6.5% |
| 66–70 | 9% / 7.5% | 3.5% / 2.5% | 5% / 5% |
| > 70 | 7.5% / 5% | 3.5% / 2.5% | 5% / 2.5% |

#### 2020-01-01 — OW ceiling 6000, AW annual ceiling 102000

| Age | Standard | PR Yr1 | PR Yr2 |
|---|---|---|---|
| <= 55 | 17% / 20% | 4% / 5% | 9% / 15% |
| 56–60 | 14.5% / 15% | 4% / 5% | 7.5% / 8.5% |
| 61–65 | 11% / 9.5% | 3.5% / 3.5% | 6% / 6% |
| 66–70 | 9% / 7.5% | 3.5% / 2.5% | 5% / 5% |
| > 70 | 7.5% / 5% | 3.5% / 2.5% | 5% / 2.5% |

### 1.2 Exemption classes

Source: `statutory/cpf.go`, `CalculateCPF` (first `switch`), and the default
branch after rate selection.

- `EP`, `SPass`, `WP` → **all zero**, `isAwEligible = false`. **code**.
- Any other citizenship string that is not `Citizen`, `PR_Yr1`, `PR_Yr2`,
  `PR_Yr3Plus` (e.g. `Foreigner`, blank, typo) → **all zero**, after the $50
  floor check. **code** (fails closed to "no CPF", not to "charge CPF").
- PR status is first normalised by `payroll/proration.go`,
  `CalculatedCitizenship(status, spr_date, month)`:
  `diff = (periodYear - sprYear)*12 + (periodMonth - sprMonth)`;
  `diff < 12` → `PR_Yr1`, `< 24` → `PR_Yr2`, else `PR_Yr3Plus`.
  Missing `spr_date` leaves the stored status unchanged; a negative diff
  (SPR date in the future) falls into `PR_Yr1`. **code**.
- `pr_full_cpf_opt_in = 1` puts any PR status on the `Standard` set. **code**.

### 1.3 Subject wages, $50 floor, OW ceiling

Source: `statutory/cpf.go`, `CalculateCPF`; call site
`payroll/calc_pay.go`, `finishEmployee`.

- Ordinary wages passed in: `ow_wages = round2(basic + otPay + allowances)`,
  where `basic` is already net of unpaid-leave deductions and `allowances`
  includes PH-in-lieu extra pay. **code**.
- Additional wages passed in: `aw_wages = round2(bonus + non-claim manual
  "addition" adjustments)`. Claims are excluded (see §6). **code**.
- `subjectWages = min(max(0, wages), OwCeiling)`.
- If `subjectWages <= 50` → everything zero but `isAwEligible = true`.
  50.00 exactly is exempt; 50.01 is chargeable. **code**.

### 1.4 Per-amount formula and rounding

Source: `statutory/cpf.go`, `computeCpfForWages(subject, employerRate,
employeeRate)`. Applied separately to OW and to AW — each amount gets its own
$500/$750 graduation.

```
w = max(0, subject)
if w <= 500:                     # employee pays nothing, employer pays full rate
    employee = 0
    total    = employerRate * w
elif w <= 750:                   # graduated band
    employee = (3 * employeeRate) * (w - 500)
    total    = employerRate * w + employee
else:
    total    = (employerRate + employeeRate) * w
    employee = employeeRate * w

employeeCpf = floor(employee)            # whole dollars, down
totalCpf    = round2(total)              # cents, half toward +Inf
employerCpf = max(0, totalCpf - employeeCpf)   # residual, never re-rounded
```

Figtree must keep **employee = floor**, **total = round**, **employer =
total − employee**. Rounding the employer independently produces different
cents.

**Worked example 1 (standard, 2026).** Citizen, DOB 1990, month 2026-01,
OW 5500, no AW.
`w = min(5500, 8000) = 5500`; `w > 750`, so
total = (0.17 + 0.20) × 5500 = 0.37 × 5500 = **2035.00**;
employee = floor(0.20 × 5500) = floor(1100.00) = **1100**;
employer = 2035.00 − 1100 = **935.00**.

**Worked example 2 (graduated band, 2026).** Citizen, same DOB, OW 700.
`w = 700`, so employee = (3 × 0.20) × (700 − 500) = 0.60 × 200 = 120.00;
total = 0.17 × 700 + 120 = 119.00 + 120.00 = 239.00;
employee = **120**, employer = 239 − 120 = **119.00**.
(At w = 750: employee = 0.60 × 250 = 150; total = 127.50 + 150 = 277.50 →
round2 = 278.00; employer = **128.00**.)

**Worked example 3 (PR year 1, 2026).** `PR_Yr1`, OW 3000.
employee = floor(0.05 × 3000) = **150**; total = 0.09 × 3000 = **270.00**;
employer = **120.00**.

**Worked example 4 (older table).** Citizen born 1962, month 2024-06 (age band
`yearDiff = 62` → 61–65), OW 4000, 2024 rates 11.5% / 10.5%:
employee = floor(0.105 × 4000) = **420**; total = 0.22 × 4000 = **880.00**;
employer = **460.00**.

### 1.5 Age band selection

Source: `statutory/cpf.go`, `CpfAge(dob, periodMonth)`.

```
birthYear  = parseInt(dob before first "-")        # NaN -> returns 55
payrollYear= parseInt(periodMonth before "-")
yearDiff   = payrollYear - birthYear
<=55 -> 55 band, <=60 -> 60 band, <=65 -> 65, <=70 -> 70, else 75
```

**code**, and a deliberate simplification: the birth month/day is ignored.
`1970-06-15` in `2025-06` gives `yearDiff = 55` → 17%/20%. **unresolved**:
CPF Board band changes depend on the month the age is attained, so a December
birthday gets the next band from January in this app. Figtree either copies the
year-difference rule (parity) or implements month-precise ages (correct). See
§10 Q1.

### 1.6 AW allocation and the annual ceiling

Source: `statutory/cpf.go` `AllocateAwToMonth` + `CalculateCPF`;
`payroll/calc_pay.go` passes `AwMonthsRemaining = max(1, 13 - payMonth)`.

```
awAllocated = max(0, additionalWages) / max(1, floor(awMonthsRemaining))
remaining   = max(0, 102000 - ytdOwSubject - subjectWages - ytdAwPaid)
awSubject   = min(awAllocated, remaining)
```

`awSubject` then goes through §1.4 with the same band rates. `ytdOwSubject` and
`ytdAwPaid` are the employee's earlier months of the same year
(`payroll_records.ow_subject_wages`, `aw_paid`). The ceiling is annual
(102000 for every table row), and the OW already paid this year plus this
month's OW reduce the AW room. **code**.

`AwAllocated` is reported rounded to cents; `AwSubject` is capped to the
cent only by the ceiling arithmetic (it is not separately rounded).

**Worked example 5 (bonus spread).** 2026-01, Citizen, OW 5500, bonus 12000.
`awMonthsRemaining = 13 − 1 = 12`, so awAllocated = 12000/12 = 1000.00.
remaining = 102000 − 0 − 5500 − 0 = 96500 → awSubject = **1000.00**.
AW: total = 0.37 × 1000 = **370.00**, employee = **200**, employer = **170.00**.
Month totals: employee **1300**, employer **1105**, total **2405.00**.

**Worked example 6 (December, ceiling bites).** 2026-12, Citizen, OW 5500,
bonus 6000, YTD OW subject 94000, YTD AW 0.
`awMonthsRemaining = 13 − 12 = 1` → awAllocated = 6000.00;
remaining = 102000 − 94000 − 5500 − 0 = **2500** → awSubject = 2500.00.
AW total = 0.37 × 2500 = **925.00**, employee = **500**, employer = **425.00**.
Reported `aw_allocated` = 6000.00, `aw_paid` (= awSubject) = 2500.00.

---

## 2. SDL (Skills Development Levy)

Source: `statutory/sdl.go`, `CalculateSDL`; table `statutory/rates.go`,
`sdlTables`.

| Effective from | Rate | Min levy | Max levy | Max wage (stored, unused) |
|---|---|---|---|---|
| 2020-01-01 | 0.25% | 2.00 | 11.25 | 4500.00 |

```
if gross <= 0: 0
levy = gross * 0.0025
levy = clamp(levy, 2.00, 11.25)
return round2(levy)
```

**code**. `MaxWage` is never read: the $11.25 cap does the same job at
$4500 (4500 × 0.25% = 11.25). The base is `gross_salary` as computed in §6 —
basic + OT + allowances + bonus + non-claim adjustments, after the unpaid-leave
cap, excluding claims. **code**: SDL is charged on wages above $4500 at the flat
cap, and it is charged for every employee regardless of citizenship (EP,
S Pass, Work Permit included, because `finishEmployee` calls it
unconditionally). Levies are employer cost, never deducted from the employee.

**Worked examples.** Gross 3000 → 7.50. Gross 800 → 2.00 (exactly at the
minimum). Gross 500 → 1.25 → raised to **2.00**. Gross 4500 and 5000 → 11.25 →
**11.25**. Gross 0 → **0**.

---

## 3. SHG (Self-Help Group contributions)

Source: `statutory/shg.go`, `CalculateSHG`, `NormalizeSHGOverride`;
`statutory/rates.go` for the band constants in `shg.go`.

Bands are inclusive upper bounds on **gross wages** (`gross_salary` from §6),
with a top amount above the last band. Amounts are exact dollars; no rounding
step exists.

| Fund | Bands (gross <= X → $) | Above last band |
|---|---|---|
| CDAC | 2000→0.50, 3500→1.00, 5000→1.50, 7500→2.00 | 3.00 |
| SINDA | 1000→1.00, 1500→3.00, 2500→5.00, 4500→7.00, 7500→9.00, 10000→12.00, 15000→18.00 | 30.00 |
| ECF | 1000→2.00, 1500→4.00, 2500→6.00, 4000→9.00, 7000→12.00, 10000→16.00 | 20.00 |
| MBMF | 1000→3.00, 2000→4.50, 3000→6.50, 4000→15.00, 6000→19.50, 8000→22.00, 10000→24.00 | 26.00 |

Decision order (**code**, matches the documented "auto" behaviour):

1. `wages <= 0` → `None`, 0.
2. `shg_override == "None"` → `None`, 0 (explicit opt-out).
3. `shg_override` in `{CDAC, SINDA, ECF, MBMF}` → that fund, regardless of
   race, religion or citizenship.
4. `religion` equals `muslim` (case-insensitive) → **MBMF**, for every
   citizenship including EP/S Pass/WP.
5. Citizenship must be one of `Citizen`, `PR_Yr1`, `PR_Yr2`, `PR_Yr3Plus`;
   otherwise `None`.
6. Race, case-insensitive: `chinese` → CDAC, `indian` → SINDA,
   `eurasian` → ECF; anything else → `None`.

`NormalizeSHGOverride` accepts `nil`, `""`, `auto` (any case) as auto; a legacy
opt-out boolean becomes `"None"`; anything else is an error. **code**.

Withheld from the employee; remitted by the employer with CPF (see §9). Included
in the s.32 exempt set (§4) and reported on IR8A (§7).

**Worked examples.** Chinese Citizen, gross 4800 → CDAC band <= 5000 →
**1.50**. Same employee at gross 5200 → **2.00**. Muslim EP holder, gross 2000 →
MBMF **4.50**; gross 2000.01 → **6.50**. Indian PR, gross 10000 →
SINDA **12.00**; gross 10000.01 → **18.00**. Eurasian Citizen, gross 3000 →
ECF **9.00**. Chinese employee with `shg_override = "None"`, gross 4800 →
**0.00**.

---

## 4. s.32 deduction cap as implemented

Source: `statutory/deductionscap.go`, `ClassifyDeduction`,
`EnforceDeductionCap`; call site `payroll/calc_pay.go`,
`calcApplyDeductionCap`.

**What it actually caps (code, and narrower than EA s.32):** only *absence*
deductions — the no-pay-leave deduction plus any manual deduction flagged
`isAbsence` or whose note classifies as absence. Statutory and "other"
deductions are never reduced.

Classification (`ClassifyDeduction`, case-insensitive **substring** on the note,
first match wins):

| Category | Keywords | Capped? |
|---|---|---|
| `cpf` | `cpf`, `provident fund` | no (exempt) |
| `shg` | `cdac`, `sinda`, `ecf`, `mbmf`, `shg`, `self-help`, `eurasian`, `community chest`, `comchest`, `donation`, `share` | no (exempt) |
| `court_order` | `court`, `garnishment`, `maintenance order`, `ir8a`, `income tax` | no (exempt) |
| `absence` | `absent`, `no pay`, `no-pay`, `unpaid leave`, `awp` | **yes** |
| `other` | anything else | no |

Formula:

```
gross      = max(0, gross_salary)
capPercent = 0.50 unless a caller passes another value
capAmount  = max(0, gross * capPercent)
absenceTotal   = sum of absence items (no-pay leave first, then manual deductions)
absenceAllowed = absenceTotal if absenceTotal <= capAmount else capAmount
absenceBlocked = absenceTotal - absenceAllowed
```

When the cap bites, each absence item gets
`allowed = round2(original / absenceTotal * absenceAllowed)` and
`blocked = round2(original - allowed)`. The rounding overshoot (sum of the
rounded shares minus `capAmount`, when greater than 0.005) is then subtracted
from the **last** absence item, so the allowed amounts add back to the cap.
`capped` reason text is fixed to "50%" even if a different cap percent was
passed — **code quirk**.

Application order in `finishEmployee`:

1. Compute gross from basic + OT + allowances + bonus + non-claim adjustments.
2. Run the cap over `[No-Pay Leave]` plus every manual `deduction` adjustment.
3. **Rewrite** each manual deduction's amount to its allowed amount.
4. Reduce basic by the allowed no-pay-leave amount, clamped at 0:
   `basic = max(0, round2(basic - unpaid_allowed))`.
5. Recompute gross from the reduced basic.

So the cap also drives CPF, SDL and SHG bases (they use the recomputed gross).
The cap only runs when `(unpaid > 0 || hasDeductions) && gross > 0`. **code**.

**Worked example 7.** Gross 1000, one absence item 800.
capAmount = 500; absenceAllowed = 500; blocked = **300.00**;
reason: "Deductions cap hit: absence deductions (S$800.00) exceed 50% of gross
(S$500.00). S$300.00 blocked."

**Worked example 8 (two items, rounding overshoot).** Gross 2000, cap 1000.
No-pay leave 700, manual absence deduction 500 (total 1200).
Shares: 700/1200 × 1000 = 583.333… → 583.33; 500/1200 × 1000 = 416.666… →
416.67; sum = 1000.00 → no overshoot. Allowed = 583.33 + 416.67 = 1000.00.

**Worked example 9 (overshoot absorbed).** Gross 1000, cap 500. Items 333.33
and 333.33 (total 666.66). Shares each 250.00 (333.33/666.66 × 500 = 250.00),
sum 500.00 → no overshoot. If the shares had summed to 500.01, the last item
would drop by 0.01. The rule to copy: sum the rounded shares, subtract any
excess above `capAmount` from the last absence item only.

---

## 5. Overtime and public-holiday pay

Sources: `payroll/overtime.go` (`IsOtCappedEmployee`, `TieredNormalPay`,
`CalculateDayOvertime`, `EffectiveOtHours`, `ApplyDailyCap`,
`ApplyMonthlyCap`, `OtOver72Warning`), `payroll/calc_ot.go`
(`runFullTime`, `fullTimeLog`, `runPartTime`, `partTimeLog`,
`partTimePublicHoliday`), `payroll/phinlieu.go`.

### 5.1 Multipliers (policy, EA s.38/s.88 reading)

| Situation | Hours paid as OT | Multiplier |
|---|---|---|
| Normal working day, full-time | hours worked above `standard_hours_per_day` | **1.5× flat, all employees** |
| Off day (Sat/Sun that is not the rest day) | hours above the standard day | **1.5× flat** |
| Rest day | **all** hours worked | **2.0× flat** (1.5× in custom mode without an override — code quirk) |
| Public holiday, full-time, worked | up to `standard_hours_per_day` | **2.0×** |
| Public holiday, full-time, worked | excess above the standard day | **3.0×** |
| Public holiday, part-time, worked | up to `standard_hours_per_day` | **2.0×** ("PH Pay 2.0x") |
| Public holiday, part-time, worked | excess | **1.5×** ("PH OT 1.5x") |
| Rest day, part-time | all hours | **2.0×** |

**policy**: normal-day OT is flat 1.5× for everybody, no 1.5×/2× tiers, and
**there is no 72-hour pay cap** — all worked OT is paid in full. The 72-hour
figure is a **compliance warning only**. `ApplyMonthlyCap` and
`ApplyDailyCap` exist for statutory reference and report only; they never
change pay. `ot_caps.monthly_capped_hours` and `monthly_capped_pay` are always
0; `is_capped_employee` only labels the employee.

"Standard hours per day" is the employee's `standard_hours_per_day`, default 8
(`calcStdHours`). It is **not** hard-coded 8 in the payroll engine; the
standalone `CalculateDayOvertime` helper does use a literal 8 for the PH split.

### 5.2 OT hour resolution

Source: `EffectiveOtHours(log, opts)`.

```
hoursWorked = max(0, finite(hours_worked)); std = max(0, finite(std_hours))
autoPH   = hoursWorked            if the log is a PH
autoRest = hoursWorked            if the log is the rest day (rest day wins over PH only if not PH)
else     excess = max(0, hoursWorked - std)
         autoNormal = excess if normal day
         autoOff    = excess if off day
normal = max(manual_ot_normal_hours, autoNormal)   # each category: max, never sum
off    = max(manual_ot_off_hours,    autoOff)
rest   = max(manual_ot_rest_hours,   autoRest)
ph     = max(manual_ot_ph_hours,     autoPH)
```

The `max` (not sum) rule prevents double counting when attendance already has
manual OT columns. **code**.

PH hours for the pay calculation are `calcPhTotal(log, std)`:
`max(hoursWorked, hoursWorked + otNormalHours when hoursWorked <= std,
otPhHours)` — i.e. `hoursWorked` if over the standard day, otherwise
`hoursWorked + otNormalHours`, and never less than `otPhHours`.

### 5.3 Day classification

Full-time (`fullTimeLog`), with `mode` = employee override else company
`rest_day_mode`, default `"sunday"`:

- `isPh` = date is in the holiday set **and** mode is not `custom`.
- `isNormalDay` = (no override or override `"Normal"`) and not PH and
  (`custom` mode or not a weekend day).
- `isRestDay` = not PH and ((override `"Rest"`) or (no override and mode
  `sunday` and day-of-week 0)).
- `isOffDay` = not PH and not normal and not rest and weekend and mode is not
  `custom`.

Part-time (`partTimeLog`):

- `isPh` = override `"PH"`, or no override and the date is the *designated* PH
  date for its holiday group (`designatedPhDates`).
- `isRest` = override `"Rest"`, or no override and mode `sunday` and Sunday.
- otherwise a normal/off day; weekday hours up to `std` are basic pay,
  weekend hours up to `std` are weekend basic pay, excess is 1.5× (labelled
  Weekday or Weekend).
- For a paired holiday (actual + observed) only one date is designated: actual
  date if worked, else observed date if worked, else actual date.

### 5.4 Ordinary-rate derivation

Source: `payroll/calc_ot.go`, `newCalcAcc`; `leave/calc.go`,
`GrossDailyRate`.

```
Full-time hourly rate  = 12 * monthly_basic / (52 * weekly_hours)
                         (weekly_hours used as stored; no default here)
Part-time hourly rate  = basic_salary          # stored as an hourly rate
Log rate               = weekday_rate override (weekday log) or
                         weekend_rate override (weekend log) or hourly rate
Full-time gross daily rate (leave / PH-in-lieu) =
    12 * basic / (52 * daysPerWeek),
    daysPerWeek = clamp(round(weekly_hours / std_hours), 1, 6)   # default 44 / 8
Part-time gross daily rate = hourly basic * std_hours (default 8)
```

With the common 44 h / 8 h day, `daysPerWeek = round(5.5) = 6` and the daily
rate is `basic / 26`; the OT hourly rate is `basic / 190.667`. These are
**different divisors** — do not derive one from the other.

The rest-day and off-day buckets use the **weekend** override when set; normal
OT uses the **weekday** override. PH pay uses the per-log rate (weekend rate on
a weekend PH, weekday rate on a weekday PH). **policy**.

### 5.5 Worked examples

Basic 2600, weekly 44, std 8, no overrides:
hourly = 12 × 2600 / (52 × 44) = 31200 / 2288 = 13.636363…;
daily = 12 × 2600 / (52 × 6) = 31200 / 312 = **100.00**.

**10. Normal-day OT, 10 h worked on a weekday.**
excess = 10 − 8 = 2 h → pay = 2 × 1.5 × 13.636363… = **40.91**.
(A 10-hour log with 10 OT hours entered manually instead: 10 × 1.5 ×
13.636363… = 204.5454… → **204.55**.)

**11. Rest day, 8 h worked.** 8 × 2.0 × 13.636363… = 218.1818… → **218.18**,
on top of the unchanged monthly basic.

**12. Off day (Saturday, default Sunday-rest mode), 4 h worked.**
autoOff = max(0, 4 − 8) = 0 → **0.00 OT**. At 10 h → 2 × 1.5 × 13.636363… =
**40.91**. See §10 Q3: the first 8 off-day hours are unpaid.

**13. Full-time PH, 10 h worked, no override.** log rate = 13.636363…;
first 8 h: 8 × 2.0 × 13.636363… = 218.1818… → **218.18**;
excess 2 h: 2 × 3.0 × 13.636363… = 81.8181… → **81.82**; OT total **300.00**,
plus the full monthly basic (the holiday is already inside basic pay).

**14. Part-time PH, $12/h, 8 h worked.** 8 × 2.0 × 12 = **192.00**; the worked
hours are *not* also added to basic pay. At 10 h: 8 h × 2.0 × 12 = 192.00 plus
2 h × 1.5 × 12 = **36.00**, total **228.00**.

**15. 72-hour warning.** Total OT this run 80 h → `over_72h_warning = true`,
`over_72h_hours = 8`; pay unchanged.

### 5.6 PH-in-lieu (unworked or rest-day PH) — policy, `phinlieu.go`

`ResolveMonthPhs` + `ResolvePhInLieu`, in this order:

1. `custom` rest-day mode and full-time: worked PH by a non-shift-worker → pay
   0, "paid at 2x/3x by OT engine"; otherwise **one extra day** at the daily
   rate (shift worker, worked or not).
2. Worked PH, non-shift-worker → pay 0 (OT engine pays it).
3. Sunday PH with a recorded observed date → `no_action` (the observed date is
   handled separately).
4. PH on the employee's rest day → apply the admin `ph_in_lieu` setting:
   `extra_pay` → one daily rate; `off_day` → off-in-lieu, pay 0;
   unset/`none` → shift worker gets the extra day, everyone else gets
   `no_action` **plus a compliance flag**.
5. Sunday PH with no observed replacement → same `ApplyInLieu` step.
6. Full-time shift worker (`employees.shift_worker = 1`) → **unconditional**
   one extra day at the daily rate, whatever the rest-day mode.
7. Unworked PH on a normal working day → `no_action`, pay 0.

Per holiday *group* at most one extra day or off day is granted; later members
of a paired group are capped with a reason naming the date already paid. A
full-time shift worker's default is extra pay even when `ph_in_lieu` is unset;
an explicit `off_day` wins. Part-time employees never get automatic PH-in-lieu
pay. Daily rate = gross daily rate from §5.4, `round2` per item. Total extra
pay is added to allowances and therefore to OW/CPF/SDL bases.

**Worked example 16.** Basic 2600, 44 h/week → daily **100.00**. Shift worker
with one unworked PH → PH-in-lieu **100.00**, added to the allowances line and
to OW.

---

## 6. Proration, unpaid leave, claims, gross and net

### 6.1 Full-time proration

Source: `payroll/proration.go` `ProrationDays`; `calc_ot.go` `runFullTime`.

Triggered only when `join_date > period_start` or
`effective_resign_date < period_end`. (A fixed-term contract also ends at
`contract_end_date`; the earlier of that and `resign_date` is used.)

```
total  = working days from period start to period end inclusive
         (Mon-Fri, excluding holidays in the period)
worked = days in [join_date, resign_date] among those
ratio  = worked / total          # only applied when worked < total
basic        = monthly_basic / total * worked
allowances  *= ratio             # each display row rounded to cents
details      = "Prorated: <worked>/<total> working days worked."
```

The period is the custom `start_date`..`end_date` when one is supplied, so a
cross-month custom run prorates against that run, not against a calendar month.
**code**. OT is not prorated; the hourly rate is unchanged.

**Worked example 17.** Basic 2600, March 2026, join 2026-03-16.
March 2026 has 22 weekdays; 16–31 March has 12. basic = 2600/22 × 12 =
1418.1818… → **1418.18**. An allowance of 100 becomes 100 × 12/22 = 54.5454… →
**54.55**.

**Worked example 18 (custom period).** Period 2026-09-28..2026-10-27 with
join 2026-10-05: 22 weekdays in the period, 17 from the join date → ratio
17/22. Basic 3300 → 3300/22 × 17 = **2550.00**.

### 6.2 Unpaid leave

Source: `calc_pay.go` `leaveLines`, `finishEmployee`; `leave/calc.go`
`CountLeaveDays`, `GrossDailyRate`.

- Only approved leave overlapping the period counts, clipped to the period.
- Days = `is_half_day ? 0.5 : CountLeaveDays(from, to)` with weekends and
  public holidays **excluded**.
- Paid leave is listed with pay 0 (the salary already covers it).
- Unpaid leave deducts `round2(gross_daily_rate × days)` per record; label
  `No-Pay Leave (<type name>)`, or `No-Pay Leave (Unpaid)` when unnamed.
- Total deduction runs through the s.32 absence cap (§4), then reduces basic
  (clamped at 0) and gross is recomputed.
- Part-time employees have no basic to reduce, so the deduction is limited to
  the cap and to the gross clamp; an unpaid day with no attendance already
  produces no hourly pay.

**Worked example 19.** Basic 2600, 44 h/week → daily 100.00. Three days unpaid
leave = 300.00. Gross 2600 → cap 1300, 300 ≤ 1300 so the full **300.00** is
deducted; basic 2300.00, gross **2300.00**, employee CPF = floor(0.20 × 2300) =
**460**, employer = 851 − 460 = **391.00**.

### 6.3 Claims as reimbursements (policy)

**policy** (captain decision 2026-12-05, `AGENTS.md`): expense claims are not
wages.

- An approved claim becomes an adjustment
  `{id: "claim_<id>", type: "addition", isClaim: true, claimId, category,
  claimDate, note: "Approved Claim: <category> - <desc> (<date>)"}`.
- Claim-flagged additions are **excluded** from gross salary, OW, AW, CPF, SDL,
  SHG and the deduction cap. They are added **after** the net-pay clamp and paid
  in full: `net = max(0, round2(gross - employeeCpf - shg)) + claimsTotal`.
- `payroll_records.claims_paid` stores the reimbursed amount at lock time.
  **NULL means a legacy row whose gross already includes the reimbursement**
  (the journal relies on this to keep old runs balanced).
- Duplicate claim lines are dropped by `id` or by equal non-zero `claimId`.
- Manual adjustments with `isClaim` are treated the same way.

**Worked example 20.** Gross wages 3000, employee CPF 600, SHG 1.50, approved
claim 250. net = max(0, 3000 − 600 − 1.50) + 250 = 2398.50 + 250 =
**2648.50**. SDL is charged on 3000 (not 3250); CPF on 3000.

### 6.4 Gross and net formulas (code, `finishEmployee`)

```
basic        = round2(prorated monthly basic, then less allowed unpaid leave)
otPay        = round2(sum of every OT/PH line)
allowances   = sum of the allowance list (+ PH-in-lieu extra pay)
bonus        = bonus for the month
adjTotal     = sum(non-claim additions) - sum(non-claim deductions), after cap rewrite
gross        = round2(basic + otPay + allowances + bonus + adjTotal)
owWages      = round2(basic + otPay + allowances)
awWages      = round2(bonus + non-claim additions)
employeeCpf/employerCpf/shg/sdl   per §1, §2, §3
net          = round2(max(0, round2(gross - employeeCpf - shg))) + claimsTotal
```

Manual adjustments are kept only when `type` is `addition` or `deduction`, the
amount is a finite positive number, and the note is non-empty (trimmed, cut to
200 UTF-16 units). A missing id becomes `adj_<index>`. **code**.

Excluded from gross on purpose: employer CPF, SDL, claims, and
`annual_leave_encashment` (encashment is computed after net pay for part-time
employees and is informational only).

---

## 7. IR8A and OED export field lists

### 7.1 IR8A

Source: `internal/ir8a/records.go` (`deriveRecord`, `buildRecords`) and
`workbook.go` (`toTemplateRow`). One row per employee with at least one
approved payroll month in the year. Sheet `IR8A`, header row 5, data from row 6,
44 columns A..AR, max 200 records per part (`part_count = max(1, ceil(n/200))`).

Aggregation from `payroll_records` (only `status = 'Approved'`, months
`YYYY%`):

| Field | Derivation |
|---|---|
| Gross Salary (O) | `floorDollar(sum(round2(basic_pay_paid + ot_pay_paid + ph_in_lieu_pay)))` |
| Bonus (P) | `floorDollar(sum(bonus_paid))` |
| Allowances (U) | `floorDollar(sum(allowances) + sum(addition adjustments))`, manual deductions whose note classifies as SHG go to Donations instead |
| Annual leave encashment | `floorDollar(sum(annual_leave_encashment))` (extra JSON field, not a template cell) |
| Employee CPF (AO) | `ceilDollar(sum(employee_cpf))` |
| Donations (AP) | `ceilDollar(sum(shg where type in CDAC/SINDA/ECF) + SHG-classified manual deductions)` |
| MBMF (AQ) | `ceilDollar(sum(shg where type = MBMF))` |
| Life insurance (AR) | `ceilDollar(supplementary.life_insurance_premiums)` |

Column map (A..AR): A *Record No.; B *ID Type (NRIC/FIN); C *ID No.;
D *Full Name; E *Sex; F *Date of Birth; G Designation; H Residential Address;
I Address Details; J Postal Code; K Country/Region (blank); L Date of
Commencement; M Date of Cessation; N Bank salary credited; O a) Gross Salary;
P b) Bonus; Q Date bonus paid; R c) Director's fee; S Date approved;
T d1–d8 total (blank, auto); U d1) Allowances; V d2) Gross Commission;
W gratuity indicator (blank); X d3(a) Gratuity/Notice/Ex-gratia;
Y loss-of-office indicator (blank); Z d3(b) Compensation for loss of office;
AA d4(a) Retirement fund name; AB d4(b) Accrued from 1993;
AC d5) Overseas pension; AD d6) Excess employer CPF; AE/AF d7 share options
(blank); AG d8) Benefits-in-kind (blank); AH Appendix 8A indicator (blank);
AI e(i) Exempt indicator; AJ e(ii) Amount; AK f) Tax borne by employer;
AL f(i) Amount; AM f(ii) Fixed tax borne by employee; AN g) Section 45;
AO Employee CPF; AP Donations; AQ MBMF; AR Life insurance.

Validation and defaults (**code**):

- `ID Type` from the first NRIC/FIN letter: S/T → NRIC, F/G/M → FIN; anything
  else is a blocking error ("must start with S, T, F, G, or M").
- Blocking errors (whole export refused): missing name; invalid ID type/missing
  ID; gender not exactly `Male`/`Female`; DOB or join date not `YYYY-MM-DD`.
- Warnings only: missing bank name; address without a trailing 6-digit postal
  code (address omitted); invalid resignation date (cessation omitted).
- Cessation date: `resign_date`; else a non-permanent contract's
  `contract_end_date` when it falls in the reported year.
- Bonus paid date: supplementary value, else the last calendar day of the
  latest month with a positive bonus.
- General warning always emitted: benefits-in-kind (d8) need an Appendix 8A
  entry in myTax after import.

### 7.2 OED (MOM Employee Listing v3.6)

Source: `internal/oed/derive.go` (`DeriveRecord`), `build.go`
(`ToTemplateRow`), `workbook.go`, `constants.go`. Template sheet `sheet1`,
UEN written to `C4`, header row 6, data from row 7, columns **B..AI** (34
cells; column A is left blank like MOM's own file). File name = UEN with
non-alphanumerics stripped, `.xlsx`. No error may remain or the export is
refused (HTTP 422 with the issue list).

| Col | Field | Rule |
|---|---|---|
| B | Full name | employee name, trimmed; required |
| C | ID Type | citizenship → `Singapore Citizen/ PR` (any PR year), `Employment Pass`, `S Pass`, `Work Permit`; unmapped is an error |
| D | ID No. | NRIC/FIN uppercased, trimmed; required |
| E | Date joined | `DDMMYYYY` |
| F | Highest education | must be one of MOM's coded levels; blank = warning |
| G | PWM job level | blank → `Not Applicable`; must be in the list |
| H | Main job title | required |
| I | Main job duties | blank = warning |
| J–N | PWM description, MAS survey fields | blank |
| O | Occupation group | MOM list; blank = warning |
| P | Type of employee | `NIL` for a full month; `Worked partly or not at all in the month` when part-time, joined mid-month or left mid-month; a stored override must be in the list |
| Q | Full-Time / Part-Time | `employment_type` |
| R | Department | blank = warning |
| S | Contractual hours/week | 1 decimal; required > 0; full-time under 35 h and part-time at 35 h+ are warnings |
| T | Total paid OT hours | `ot_15 + ot_20 + ot_30` hours, 2 dp, blank when 0 |
| U | Unpaid leave days | 2 dp, from approved unpaid leave rows |
| V | Paid leave days | 2 dp, from approved paid leave rows |
| W | Total working days | Mon-Fri minus holidays in the month |
| X | Actual days/hours worked | part-time → `hours_worked` sum; full-time → `max(0, employee_working_days - unpaid_leave_days)` |
| Y | Mode of payment | stored value or `Month` (full-time) / `Hour` (part-time) |
| Z | Basic wage | stored monthly basic (full-time) or hourly rate (part-time); required > 0; a mode mismatch is a warning |
| AA | Gross wage | see formula below, 2 dp |
| AB | Annual leave entitlement | full-year paid AL balance, not prorated; 0 for part-time |
| AC | Premise type | employee override else company default; required |
| AD | Postal code | 6 digits required when the premise needs an address; `NIL` for Mobile / Work from Home / Stationed Overseas |
| AE | Street name | same rule |
| AF | Date left | `DDMMYYYY`, only when the resignation falls inside the month |
| AG | Mode of leaving | required when the employee left this month; MOM list |
| AH, AI | MOM feedback columns | blank |

OED gross wage (`ComputeGrossWage`, MOM Note 9):

```
gross = basic_pay_paid + ot_pay_paid + ph_in_lieu_pay + allowances
        + every non-lump-sum "addition" adjustment
excludes: bonus, incentives, employer CPF, SDL, employee CPF,
          and additions whose note matches
          /bonus|gratuit|encash|ex-/exgratia|severance|retrench|golden|lump-sum|incentive/i
```

Additions are the adjustment list's `type = "addition"` entries, including
claims (MOM counts reimbursements as gross wage even though Figtree's payroll
does not). `encashment_pay` is carried as its own field and never added.

**Worked example 21.** July 2026, basic 2600, OT 300, allowance 100, one
non-lump-sum addition 50, one addition noted "Bonus 500". OED gross =
2600 + 300 + 100 + 50 = **3050.00** (the bonus line is excluded).

---

## 8. Bank GIRO file

Source: `internal/bank/giro.go`, `FormatGiro` + `EscapeCSVField`. Only the
`generic` layout exists; DBS IDEAL / OCBC Velocity are deliberately not
implemented without a verified bank spec.

- CSV, one header row, CRLF between records, **no trailing newline**.
- Header: `Employee Name,NRIC/FIN,Bank Name,Bank Code,Bank Account,Amount (Net Salary)`
- One row per locked payroll record that has a non-null bank name and account
  number, ordered by employee name ascending. Amount = `toFixed(net_pay, 2)`.
- Escaping (OWASP CSV-injection guard): a value starting with `=`, `+`, `-`,
  `@`, TAB or CR gets a leading apostrophe; a value containing `"`, `,`, CR or
  LF is wrapped in double quotes with inner quotes doubled.
- Unsupported format name → error `Unsupported bank export format: <x>.
  Supported: generic`.

**Worked example 22** (synthetic):

```
Employee Name,NRIC/FIN,Bank Name,Bank Code,Bank Account,Amount (Net Salary)
<Synthetic Name>,S0000000A,DBS Bank Ltd,7171,0123456789,1234.50
"<Synthetic, Name>",S0000001B,OCBC,,5500123456,'-12.50
```

Rows are not net-positive: a negative net pay is written as-is (prefixed with
`'`), so Figtree must not silently drop or zero negatives. **unresolved**: the
real banks reject negatives; see §10 Q5.

---

## 9. Payroll GL journal mapping

Source: `internal/journal/journal.go`, `Build`, `DefaultAccounts`,
`balance`. Two journals: **Payroll accrual** and **Payment** (settlement).

Default chart (per company overridable through `companies.payroll_gl_map`,
merged key by key):

| Key | Default code / name |
|---|---|
| basic | 6000 Basic salaries |
| overtime | 6010 Overtime |
| allowances | 6020 Allowances |
| bonus | 6030 Bonus |
| employer_cpf | 6040 Employer CPF |
| sdl | 6050 Skills Development Levy |
| claims | 6060 Staff claims and reimbursements |
| other_payroll_costs | 6070 Other payroll costs |
| cpf_payable | 2100 CPF payable |
| sdl_payable | 2110 SDL payable |
| shg_payable | 2120 Self-help group contributions payable |
| net_pay_payable | 2200 Net salaries payable |
| other_deductions_payable | 2210 Other payroll deductions payable |
| bank | 1000 Bank |
| rounding | 9999 Payroll rounding |

Accrual lines (amounts are the per-employee totals summed, then rounded):

| Debit | Credit |
|---|---|
| Basic wages (basic) | Other payroll deductions |
| Overtime (ot_pay) | CPF payable = **employee + employer CPF** |
| Allowances, incl. PH-in-lieu | SDL payable |
| Bonus | SHG payable |
| Expense claim reimbursements | Net pay payable |
| Other payroll additions | |
| Employer CPF | |
| Skills Development Levy | |

Payment/settlement lines: debit Net salaries payable (net), CPF payable
(employee + employer), SDL payable, SHG payable; credit Bank for the total of
all four. SDL and SHG are collected by the CPF Board with CPF, so 2110/2120 are
cleared in the same settlement entry.

Rules:

- Employer CPF and SDL are employer costs, debited to expense, never deducted
  from wages.
- Claims are debited to a reimbursement account and credited inside net pay
  payable; they never touch the wage accounts.
- A one-cent imbalance is plugged to the rounding account; zero lines are
  dropped; the report fails if debits and credits differ by more than 0.005.
- `claims_paid = NULL` on legacy rows means the reimbursement is already inside
  gross; those amounts are added back when reconciling wages to gross.
- Journals are snapshots tied to a payroll run; editing the account map never
  changes a reprinted journal.
- Four fixed notes are printed, including "No GST applies to payroll."

### 9.1 Salary calculation line-item vocabulary

`basic_breakdown_json` (full-time: leave rows only; part-time: hourly rows
first):

- `Weekday Hourly Work` — hours, rate, pay
- `Weekend Hourly Work` — hours, rate, pay
- `<Leave Type> (Paid)` — days, pay omitted
- `No-Pay Leave (<Leave Type>)` — days, negative amount and pay

`ot_detail_json` (label, hours, rate, pay; repeated label+rate merges into one
row):

- `OT - 1.5x (Normal)`
- `OT - 1.5x (Off-day)`
- `OT - 1.5x (Rest-day)` — custom mode without an override only
- `OT - 2.0x (Rest-day)`
- `OT - 2.0x (PH)`
- `OT - 3.0x (PH Excess)`
- `OT - 1.5x (Weekday)` — part-time normal day
- `OT - 1.5x (Weekend)` — part-time weekend
- `PH Pay 2.0x (<Holiday Name>)` — part-time
- `PH OT 1.5x (<Holiday Name>)` — part-time excess

Note the deliberate mismatch: the full-time PH labels say 2.0x/3.0x, the
part-time PH labels say 2.0x/1.5x. Figtree must keep both spellings verbatim
(rebranded only if a name is ever branded, which none are).

Other named amounts: `PH-in-lieu` (allowance row), `shg_type`
(`CDAC`/`SINDA`/`ECF`/`MBMF`/`None`), `ot_breakdown` buckets `1.5x`, `2.0x`,
`3.0x` with hours and pay.

---

## 10. Open questions for James

1. **CPF age bands.** The app uses `payroll year − birth year` and ignores the
   birth month, so anyone born later in the year moves up a band in January.
   Copy the approximation (exact parity) or use the CPF Board month-of-birthday
   rule (more correct, different numbers around birthdays)? Default if
   unanswered: copy the app, and record the divergence.
2. **CPF table versions.** The newest row is 2026-01-01. Figtree needs a place
   for James to add future rows (and the 2027+ CPF changes) without a code
   change. Confirm the table lives in a data file, not Rust constants.
3. **Off-day pay quirk.** On a Saturday (default Sunday rest day) only hours
   *above* the standard day earn 1.5x; 4 hours of Saturday work pays nothing
   extra. Copy as-is or pay all off-day hours at 1.5x?
4. **Worked-PH total.** A full-time employee who works a 10-hour PH receives
   basic (which already covers the holiday) plus 2x/3x OT — roughly 3x/4x for
   the day. Confirm this "OT on top of holiday pay" reading is intended, or
   whether PH OT should replace the day's basic.
5. **GIRO negative net pay.** The export writes negatives (with a CSV-injection
   apostrophe). Should Figtree block the file, exclude the employee, or keep the
   app's output for parity? Also: the app has no DBS IDEAL / OCBC Velocity
   layout — does Figtree need one, and against which bank spec?
6. **s.32 scope.** The cap only limits absence deductions; loan repayments,
   advances and similar "other" deductions are never capped, and the reason text
   always says 50%. Copy, or implement EA s.32 over all non-statutory
   deductions?
7. **Deduction classifier keywords.** `share` maps a deduction note to the SHG
   category fluently enough to catch "Share option purchase"; `income tax` and
   `ir8a` map to the court-order category. Keep the substring matcher for
   parity, or make the category an explicit field?
8. **72-hour warning scope.** `OtOver72Warning` receives this **run's** OT
   hours, not the month-to-date total, even though the comment says "month".
   A twice-monthly run can never warn. Warn per run (copy), or per month using
   the `payroll_ot_accrual` ledger?
9. **Proration basis.** Full-time basic uses Mon-Fri working days excluding
   holidays; the daily rate for leave uses `basic/26`. The two are already
   inconsistent with each other in the source. Keep both, or unify?
10. **IR8A gross excludes allowances.** Column O sums basic + OT + PH-in-lieu
    only; allowances go to column U. IRAS accepts this shape, but James should
    confirm the accountant expects allowances reported separately rather than
    inside gross.
11. **Claims in OED gross.** Figtree's payroll excludes reimbursements from
    gross, but the OED listing adds every non-lump-sum addition, claims
    included. Confirm the OED report should keep counting claims as gross wage
    (MOM's Note 9 reading) while CPF/SDL ignore them.
12. **Allowance rounding.** Prorated allowances are rounded per display row but
    the gross uses the unrounded sum, so the breakdown can be one cent off the
    total. Keep the quirk or round the sum as well?

---

## 11. Implementation notes for Figtree

- Money stays `i64` cents; rates are `rust_decimal`. The CPF graduation and the
  employee-floor/total-round split must be done on decimals, not floats, but
  must reproduce the JS results above (the source itself computes in floats, so
  goldens come from the Go package, not from re-derived maths).
- Store the effective date with every rate row and select "newest row with
  `effective_from <= period`", matching `GetCpfParams` / `GetSdlParams` /
  `GetOtParams`.
- Keep the exemption list (`EP`, `SPass`, `WP`) and unknown-status-fails-closed
  behaviour.
- Keep the OW/AW split: basic + OT + allowances is OW; bonus + non-claim
  additions is AW; each is capped and graduated separately.
- Keep `/26` for the daily rate and `12·basic/(52·weekly_hours)` for the hourly
  rate. They are not the same divisor.
- The deduction cap rewrites deduction amounts and feeds CPF/SDL/SHG. It is not
  a display-only calculation.
- Claims must be excluded from every wage base and added after the net clamp.
- Journals are reports, not GL postings; a Figtree company may post them
  manually or, later, automatically — out of scope here.

Fixtures: none are committed. The worked examples above are hand-computed and
can become `spec/payroll-sg/*.json` synthetic cases once Figtree's engine
exists; regenerate expected values by running the Go packages on the same
synthetic inputs, never from the app's own goldens.
