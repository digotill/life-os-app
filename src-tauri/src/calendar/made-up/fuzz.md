# Home

- id: cal-home
- color: #9b3346
- main: yes

## Dentist
- when: 2026-12-22 10:00 to 11:00
- id: aaaa
- zone: Europe/London
- note: Bring the card\nand the letter

## Standup
- when: 2026-10-05 09:30 to 09:45
- id: bbbb
- zone: Europe/London
- repeat: FREQ=WEEKLY;BYDAY=MO,WE;UNTIL=20270330T225959Z
- skip: 2026-12-21 09:30
- pause: 2026-12-24 to 2027-01-02
- also: 2026-12-29 09:30

## Standup, later
- when: 2026-12-23 11:00 to 11:15
- id: bbbb_20261223T093000Z
- zone: Europe/London
- of: bbbb 2026-12-23 09:30

## Rent
- when: 2026-01-31
- id: cccc
- repeat: FREQ=MONTHLY;BYMONTHDAY=-1

## Night shift
- when: 2026-10-24 23:30 to 2026-10-25 06:00
- id: dddd
- zone: Europe/London
- repeat: FREQ=DAILY;INTERVAL=3;COUNT=40

## Leap
- when: 2028-02-29
- id: eeee
- repeat: FREQ=YEARLY
