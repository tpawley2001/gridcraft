//! FORECAST.ETS/FORECAST.ETS.STAT over impulse series (one point bumped, every position, m=4 and m=3), noisy series per season length 2..12, and one m=4 series cut to lengths 8..32 (1130s)
//! Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.
//! Tolerance: relative 1e-6 (absolute 1e-9 near zero): the smoothing parameters come from a search.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[allow(dead_code)]
enum Want {
    Num(f64),
    Text(&'static str),
    Bool(bool),
    Err(&'static str),
}

fn set(wb: &mut Workbook, a1: &str, c: Cell) {
    wb.sheet_mut(0).unwrap().cells.set(CellRef::parse(a1).unwrap(), c);
}

fn book() -> Workbook {
    #[allow(unused_mut)]
    let mut wb = Workbook::new();
    set(&mut wb, "C1", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(F1:F16,E1:E16,1,4)"#.into())));
    set(&mut wb, "E1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "F1", Cell::value(Value::Number(122.0)));
    set(&mut wb, "G1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "H1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "I1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "J1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "K1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "L1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "M1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "N1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "O1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "P1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "Q1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "R1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "S1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "T1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "U1", Cell::value(Value::Number(112.0)));
    set(&mut wb, "V1", Cell::value(Value::Number(118.0)));
    set(&mut wb, "W1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "X1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "Y1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "Z1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "AA1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "AB1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "AC1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "AD1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "AE1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "AF1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "AG1", Cell::value(Value::Number(108.0)));
    set(&mut wb, "AH1", Cell::value(Value::Number(107.241)));
    set(&mut wb, "AI1", Cell::value(Value::Number(104.632)));
    set(&mut wb, "AJ1", Cell::value(Value::Number(107.599)));
    set(&mut wb, "AK1", Cell::value(Value::Number(111.563)));
    set(&mut wb, "AL1", Cell::value(Value::Number(107.511)));
    set(&mut wb, "AM1", Cell::value(Value::Number(107.026)));
    set(&mut wb, "AN1", Cell::value(Value::Number(114.319)));
    set(&mut wb, "AO1", Cell::value(Value::Number(115.26)));
    set(&mut wb, "AP1", Cell::value(Value::Number(115.411)));
    set(&mut wb, "AQ1", Cell::value(Value::Number(107.054)));
    set(&mut wb, "AR1", Cell::value(Value::Number(109.225)));
    set(&mut wb, "AS1", Cell::value(Value::Number(106.742)));
    set(&mut wb, "AT1", Cell::value(Value::Number(107.241)));
    set(&mut wb, "AU1", Cell::value(Value::Number(108.204)));
    set(&mut wb, "AV1", Cell::value(Value::Number(106.991)));
    set(&mut wb, "AW1", Cell::value(Value::Number(113.869)));
    set(&mut wb, "AX1", Cell::value(Value::Number(114.721)));
    set(&mut wb, "AY1", Cell::value(Value::Number(112.041)));
    set(&mut wb, "AZ1", Cell::value(Value::Number(109.372)));
    set(&mut wb, "BA1", Cell::value(Value::Number(109.372)));
    set(&mut wb, "BB1", Cell::value(Value::Number(109.372)));
    set(&mut wb, "BC1", Cell::value(Value::Number(109.372)));
    set(&mut wb, "BD1", Cell::value(Value::Number(109.372)));
    set(&mut wb, "BE1", Cell::value(Value::Number(109.372)));
    set(&mut wb, "BF1", Cell::value(Value::Number(109.372)));
    set(&mut wb, "BG1", Cell::value(Value::Number(109.372)));
    set(&mut wb, "C2", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(F1:F16,E1:E16,2,4)"#.into())));
    set(&mut wb, "E2", Cell::value(Value::Number(2.0)));
    set(&mut wb, "F2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "G2", Cell::value(Value::Number(115.0)));
    set(&mut wb, "H2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "I2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "J2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "K2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "L2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "M2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "N2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "O2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "P2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "Q2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "R2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "S2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "T2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "U2", Cell::value(Value::Number(105.0)));
    set(&mut wb, "V2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "W2", Cell::value(Value::Number(109.0)));
    set(&mut wb, "X2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "Y2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "Z2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AA2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AB2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AC2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AD2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AE2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AF2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AG2", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AH2", Cell::value(Value::Number(93.939)));
    set(&mut wb, "AI2", Cell::value(Value::Number(95.064)));
    set(&mut wb, "AJ2", Cell::value(Value::Number(98.732)));
    set(&mut wb, "AK2", Cell::value(Value::Number(100.835)));
    set(&mut wb, "AL2", Cell::value(Value::Number(101.398)));
    set(&mut wb, "AM2", Cell::value(Value::Number(94.983)));
    set(&mut wb, "AN2", Cell::value(Value::Number(108.096)));
    set(&mut wb, "AO2", Cell::value(Value::Number(100.593)));
    set(&mut wb, "AP2", Cell::value(Value::Number(107.09)));
    set(&mut wb, "AQ2", Cell::value(Value::Number(104.363)));
    set(&mut wb, "AR2", Cell::value(Value::Number(108.759)));
    set(&mut wb, "AS2", Cell::value(Value::Number(104.598)));
    set(&mut wb, "AT2", Cell::value(Value::Number(109.586)));
    set(&mut wb, "AU2", Cell::value(Value::Number(110.214)));
    set(&mut wb, "AV2", Cell::value(Value::Number(105.168)));
    set(&mut wb, "AW2", Cell::value(Value::Number(112.735)));
    set(&mut wb, "AX2", Cell::value(Value::Number(112.875)));
    set(&mut wb, "AY2", Cell::value(Value::Number(108.522)));
    set(&mut wb, "AZ2", Cell::value(Value::Number(103.694)));
    set(&mut wb, "BA2", Cell::value(Value::Number(103.694)));
    set(&mut wb, "BB2", Cell::value(Value::Number(103.694)));
    set(&mut wb, "BC2", Cell::value(Value::Number(103.694)));
    set(&mut wb, "BD2", Cell::value(Value::Number(103.694)));
    set(&mut wb, "BE2", Cell::value(Value::Number(103.694)));
    set(&mut wb, "BF2", Cell::value(Value::Number(103.694)));
    set(&mut wb, "BG2", Cell::value(Value::Number(103.694)));
    set(&mut wb, "C3", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(F1:F16,E1:E16,3,4)"#.into())));
    set(&mut wb, "E3", Cell::value(Value::Number(3.0)));
    set(&mut wb, "F3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "G3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "H3", Cell::value(Value::Number(108.0)));
    set(&mut wb, "I3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "J3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "K3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "L3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "M3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "N3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "O3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "P3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "Q3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "R3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "S3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "T3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "U3", Cell::value(Value::Number(98.0)));
    set(&mut wb, "V3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "W3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "X3", Cell::value(Value::Number(109.0)));
    set(&mut wb, "Y3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "Z3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AA3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AB3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AC3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AD3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AE3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AF3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AG3", Cell::value(Value::Number(99.0)));
    set(&mut wb, "AH3", Cell::value(Value::Number(110.4)));
    set(&mut wb, "AI3", Cell::value(Value::Number(110.667)));
    set(&mut wb, "AJ3", Cell::value(Value::Number(108.175)));
    set(&mut wb, "AK3", Cell::value(Value::Number(97.474)));
    set(&mut wb, "AL3", Cell::value(Value::Number(97.987)));
    set(&mut wb, "AM3", Cell::value(Value::Number(96.285)));
    set(&mut wb, "AN3", Cell::value(Value::Number(100.374)));
    set(&mut wb, "AO3", Cell::value(Value::Number(98.974)));
    set(&mut wb, "AP3", Cell::value(Value::Number(96.798)));
    set(&mut wb, "AQ3", Cell::value(Value::Number(105.838)));
    set(&mut wb, "AR3", Cell::value(Value::Number(107.642)));
    set(&mut wb, "AS3", Cell::value(Value::Number(105.597)));
    set(&mut wb, "AT3", Cell::value(Value::Number(103.211)));
    set(&mut wb, "AU3", Cell::value(Value::Number(107.392)));
    set(&mut wb, "AV3", Cell::value(Value::Number(105.731)));
    set(&mut wb, "AW3", Cell::value(Value::Number(113.784)));
    set(&mut wb, "AX3", Cell::value(Value::Number(112.051)));
    set(&mut wb, "AY3", Cell::value(Value::Number(112.143)));
    set(&mut wb, "AZ3", Cell::value(Value::Number(96.977)));
    set(&mut wb, "BA3", Cell::value(Value::Number(96.977)));
    set(&mut wb, "BB3", Cell::value(Value::Number(96.977)));
    set(&mut wb, "BC3", Cell::value(Value::Number(96.977)));
    set(&mut wb, "BD3", Cell::value(Value::Number(96.977)));
    set(&mut wb, "BE3", Cell::value(Value::Number(96.977)));
    set(&mut wb, "BF3", Cell::value(Value::Number(96.977)));
    set(&mut wb, "BG3", Cell::value(Value::Number(96.977)));
    set(&mut wb, "C4", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(F1:F16,E1:E16,4,4)"#.into())));
    set(&mut wb, "E4", Cell::value(Value::Number(4.0)));
    set(&mut wb, "F4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "G4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "H4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "I4", Cell::value(Value::Number(107.0)));
    set(&mut wb, "J4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "K4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "L4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "M4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "N4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "O4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "P4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "Q4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "R4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "S4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "T4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "U4", Cell::value(Value::Number(97.0)));
    set(&mut wb, "V4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "W4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "X4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "Y4", Cell::value(Value::Number(124.0)));
    set(&mut wb, "Z4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AA4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AB4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AC4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AD4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AE4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AF4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AG4", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AH4", Cell::value(Value::Number(95.354)));
    set(&mut wb, "AI4", Cell::value(Value::Number(100.419)));
    set(&mut wb, "AJ4", Cell::value(Value::Number(101.159)));
    set(&mut wb, "AK4", Cell::value(Value::Number(113.023)));
    set(&mut wb, "AL4", Cell::value(Value::Number(109.807)));
    set(&mut wb, "AM4", Cell::value(Value::Number(114.303)));
    set(&mut wb, "AN4", Cell::value(Value::Number(98.96)));
    set(&mut wb, "AO4", Cell::value(Value::Number(96.536)));
    set(&mut wb, "AP4", Cell::value(Value::Number(93.76)));
    set(&mut wb, "AQ4", Cell::value(Value::Number(99.983)));
    set(&mut wb, "AR4", Cell::value(Value::Number(99.837)));
    set(&mut wb, "AS4", Cell::value(Value::Number(97.889)));
    set(&mut wb, "AT4", Cell::value(Value::Number(105.301)));
    set(&mut wb, "AU4", Cell::value(Value::Number(108.483)));
    set(&mut wb, "AV4", Cell::value(Value::Number(100.751)));
    set(&mut wb, "AW4", Cell::value(Value::Number(110.981)));
    set(&mut wb, "AX4", Cell::value(Value::Number(111.313)));
    set(&mut wb, "AY4", Cell::value(Value::Number(106.416)));
    set(&mut wb, "AZ4", Cell::value(Value::Number(94.375)));
    set(&mut wb, "BA4", Cell::value(Value::Number(94.375)));
    set(&mut wb, "BB4", Cell::value(Value::Number(94.375)));
    set(&mut wb, "BC4", Cell::value(Value::Number(94.375)));
    set(&mut wb, "BD4", Cell::value(Value::Number(94.375)));
    set(&mut wb, "BE4", Cell::value(Value::Number(94.375)));
    set(&mut wb, "BF4", Cell::value(Value::Number(94.375)));
    set(&mut wb, "BG4", Cell::value(Value::Number(94.375)));
    set(&mut wb, "C5", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(F1:F16,E1:E16,5,4)"#.into())));
    set(&mut wb, "E5", Cell::value(Value::Number(5.0)));
    set(&mut wb, "F5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "G5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "H5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "I5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "J5", Cell::value(Value::Number(130.0)));
    set(&mut wb, "K5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "L5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "M5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "N5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "O5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "P5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "Q5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "R5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "S5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "T5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "U5", Cell::value(Value::Number(120.0)));
    set(&mut wb, "V5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "W5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "X5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "Y5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "Z5", Cell::value(Value::Number(115.0)));
    set(&mut wb, "AA5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AB5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AC5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AD5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AE5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AF5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AG5", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AH5", Cell::value(Value::Number(112.133)));
    set(&mut wb, "AI5", Cell::value(Value::Number(109.382)));
    set(&mut wb, "AJ5", Cell::value(Value::Number(112.948)));
    set(&mut wb, "AK5", Cell::value(Value::Number(99.169)));
    set(&mut wb, "AL5", Cell::value(Value::Number(105.247)));
    set(&mut wb, "AM5", Cell::value(Value::Number(100.778)));
    set(&mut wb, "AN5", Cell::value(Value::Number(119.283)));
    set(&mut wb, "AO5", Cell::value(Value::Number(120.737)));
    set(&mut wb, "AP5", Cell::value(Value::Number(120.105)));
    set(&mut wb, "AQ5", Cell::value(Value::Number(102.867)));
    set(&mut wb, "AR5", Cell::value(Value::Number(100.558)));
    set(&mut wb, "AS5", Cell::value(Value::Number(98.288)));
    set(&mut wb, "AT5", Cell::value(Value::Number(104.285)));
    set(&mut wb, "AU5", Cell::value(Value::Number(101.416)));
    set(&mut wb, "AV5", Cell::value(Value::Number(105.726)));
    set(&mut wb, "AW5", Cell::value(Value::Number(105.964)));
    set(&mut wb, "AX5", Cell::value(Value::Number(110.516)));
    set(&mut wb, "AY5", Cell::value(Value::Number(107.494)));
    set(&mut wb, "AZ5", Cell::value(Value::Number(114.286)));
    set(&mut wb, "BA5", Cell::value(Value::Number(114.286)));
    set(&mut wb, "BB5", Cell::value(Value::Number(114.286)));
    set(&mut wb, "BC5", Cell::value(Value::Number(114.286)));
    set(&mut wb, "BD5", Cell::value(Value::Number(114.286)));
    set(&mut wb, "BE5", Cell::value(Value::Number(114.286)));
    set(&mut wb, "BF5", Cell::value(Value::Number(114.286)));
    set(&mut wb, "BG5", Cell::value(Value::Number(114.286)));
    set(&mut wb, "C6", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(F1:F16,E1:E16,6,4)"#.into())));
    set(&mut wb, "E6", Cell::value(Value::Number(6.0)));
    set(&mut wb, "F6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "G6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "H6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "I6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "J6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "K6", Cell::value(Value::Number(123.0)));
    set(&mut wb, "L6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "M6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "N6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "O6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "P6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "Q6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "R6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "S6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "T6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "U6", Cell::value(Value::Number(113.0)));
    set(&mut wb, "V6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "W6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "X6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "Y6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "Z6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AA6", Cell::value(Value::Number(115.0)));
    set(&mut wb, "AB6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AC6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AD6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AE6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AF6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AG6", Cell::value(Value::Number(105.0)));
    set(&mut wb, "AH6", Cell::value(Value::Number(101.417)));
    set(&mut wb, "AI6", Cell::value(Value::Number(97.626)));
    set(&mut wb, "AJ6", Cell::value(Value::Number(97.629)));
    set(&mut wb, "AK6", Cell::value(Value::Number(106.182)));
    set(&mut wb, "AL6", Cell::value(Value::Number(98.53)));
    set(&mut wb, "AM6", Cell::value(Value::Number(101.315)));
    set(&mut wb, "AN6", Cell::value(Value::Number(110.483)));
    set(&mut wb, "AO6", Cell::value(Value::Number(109.192)));
    set(&mut wb, "AP6", Cell::value(Value::Number(107.714)));
    set(&mut wb, "AQ6", Cell::value(Value::Number(99.343)));
    set(&mut wb, "AR6", Cell::value(Value::Number(102.304)));
    set(&mut wb, "AS6", Cell::value(Value::Number(98.656)));
    set(&mut wb, "AT6", Cell::value(Value::Number(100.197)));
    set(&mut wb, "AU6", Cell::value(Value::Number(100.377)));
    set(&mut wb, "AV6", Cell::value(Value::Number(104.196)));
    set(&mut wb, "AW6", Cell::value(Value::Number(110.114)));
    set(&mut wb, "AX6", Cell::value(Value::Number(106.997)));
    set(&mut wb, "AY6", Cell::value(Value::Number(110.011)));
    set(&mut wb, "AZ6", Cell::value(Value::Number(111.23)));
    set(&mut wb, "BA6", Cell::value(Value::Number(111.23)));
    set(&mut wb, "BB6", Cell::value(Value::Number(111.23)));
    set(&mut wb, "BC6", Cell::value(Value::Number(111.23)));
    set(&mut wb, "BD6", Cell::value(Value::Number(111.23)));
    set(&mut wb, "BE6", Cell::value(Value::Number(111.23)));
    set(&mut wb, "BF6", Cell::value(Value::Number(111.23)));
    set(&mut wb, "BG6", Cell::value(Value::Number(111.23)));
    set(&mut wb, "C7", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(F1:F16,E1:E16,7,4)"#.into())));
    set(&mut wb, "E7", Cell::value(Value::Number(7.0)));
    set(&mut wb, "F7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "G7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "H7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "I7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "J7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "K7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "L7", Cell::value(Value::Number(116.0)));
    set(&mut wb, "M7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "N7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "O7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "P7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "Q7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "R7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "S7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "T7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "U7", Cell::value(Value::Number(106.0)));
    set(&mut wb, "V7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "W7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "X7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "Y7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "Z7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "AA7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "AB7", Cell::value(Value::Number(130.0)));
    set(&mut wb, "AC7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "AD7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "AE7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "AF7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "AG7", Cell::value(Value::Number(120.0)));
    set(&mut wb, "AH7", Cell::value(Value::Number(115.82)));
    set(&mut wb, "AI7", Cell::value(Value::Number(117.261)));
    set(&mut wb, "AJ7", Cell::value(Value::Number(114.0)));
    set(&mut wb, "AK7", Cell::value(Value::Number(114.277)));
    set(&mut wb, "AL7", Cell::value(Value::Number(119.373)));
    set(&mut wb, "AM7", Cell::value(Value::Number(116.392)));
    set(&mut wb, "AN7", Cell::value(Value::Number(104.044)));
    set(&mut wb, "AO7", Cell::value(Value::Number(105.423)));
    set(&mut wb, "AP7", Cell::value(Value::Number(105.791)));
    set(&mut wb, "AQ7", Cell::value(Value::Number(117.359)));
    set(&mut wb, "AR7", Cell::value(Value::Number(121.064)));
    set(&mut wb, "AS7", Cell::value(Value::Number(121.359)));
    set(&mut wb, "AT7", Cell::value(Value::Number(97.984)));
    set(&mut wb, "AU7", Cell::value(Value::Number(98.756)));
    set(&mut wb, "AV7", Cell::value(Value::Number(99.344)));
    set(&mut wb, "AW7", Cell::value(Value::Number(107.054)));
    set(&mut wb, "AX7", Cell::value(Value::Number(109.908)));
    set(&mut wb, "AY7", Cell::value(Value::Number(102.916)));
    set(&mut wb, "AZ7", Cell::value(Value::Number(103.731)));
    set(&mut wb, "BA7", Cell::value(Value::Number(103.731)));
    set(&mut wb, "BB7", Cell::value(Value::Number(103.731)));
    set(&mut wb, "BC7", Cell::value(Value::Number(103.731)));
    set(&mut wb, "BD7", Cell::value(Value::Number(103.731)));
    set(&mut wb, "BE7", Cell::value(Value::Number(103.731)));
    set(&mut wb, "BF7", Cell::value(Value::Number(103.731)));
    set(&mut wb, "BG7", Cell::value(Value::Number(103.731)));
    set(&mut wb, "C8", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(F1:F16,E1:E16,8,4)"#.into())));
    set(&mut wb, "E8", Cell::value(Value::Number(8.0)));
    set(&mut wb, "F8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "G8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "H8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "I8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "J8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "K8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "L8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "M8", Cell::value(Value::Number(115.0)));
    set(&mut wb, "N8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "O8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "P8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "Q8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "R8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "S8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "T8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "U8", Cell::value(Value::Number(105.0)));
    set(&mut wb, "V8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "W8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "X8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "Y8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "Z8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AA8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AB8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AC8", Cell::value(Value::Number(121.0)));
    set(&mut wb, "AD8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AE8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AF8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AG8", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AH8", Cell::value(Value::Number(103.46)));
    set(&mut wb, "AI8", Cell::value(Value::Number(100.83)));
    set(&mut wb, "AJ8", Cell::value(Value::Number(101.377)));
    set(&mut wb, "AK8", Cell::value(Value::Number(106.292)));
    set(&mut wb, "AL8", Cell::value(Value::Number(105.845)));
    set(&mut wb, "AM8", Cell::value(Value::Number(106.539)));
    set(&mut wb, "AN8", Cell::value(Value::Number(105.264)));
    set(&mut wb, "AO8", Cell::value(Value::Number(99.459)));
    set(&mut wb, "AP8", Cell::value(Value::Number(105.264)));
    set(&mut wb, "AQ8", Cell::value(Value::Number(113.677)));
    set(&mut wb, "AR8", Cell::value(Value::Number(116.712)));
    set(&mut wb, "AS8", Cell::value(Value::Number(112.553)));
    set(&mut wb, "AT8", Cell::value(Value::Number(122.709)));
    set(&mut wb, "AU8", Cell::value(Value::Number(116.177)));
    set(&mut wb, "AV8", Cell::value(Value::Number(115.591)));
    set(&mut wb, "AW8", Cell::value(Value::Number(106.38)));
    set(&mut wb, "AX8", Cell::value(Value::Number(107.481)));
    set(&mut wb, "AY8", Cell::value(Value::Number(102.519)));
    set(&mut wb, "AZ8", Cell::value(Value::Number(97.907)));
    set(&mut wb, "BA8", Cell::value(Value::Number(97.907)));
    set(&mut wb, "BB8", Cell::value(Value::Number(97.907)));
    set(&mut wb, "BC8", Cell::value(Value::Number(97.907)));
    set(&mut wb, "BD8", Cell::value(Value::Number(97.907)));
    set(&mut wb, "BE8", Cell::value(Value::Number(97.907)));
    set(&mut wb, "BF8", Cell::value(Value::Number(97.907)));
    set(&mut wb, "BG8", Cell::value(Value::Number(97.907)));
    set(&mut wb, "C9", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,F1:F16,E1:E16,4)"#.into())));
    set(&mut wb, "E9", Cell::value(Value::Number(9.0)));
    set(&mut wb, "F9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "G9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "H9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "I9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "J9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "K9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "L9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "M9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "N9", Cell::value(Value::Number(138.0)));
    set(&mut wb, "O9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "P9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "Q9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "R9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "S9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "T9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "U9", Cell::value(Value::Number(128.0)));
    set(&mut wb, "V9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "W9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "X9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "Y9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "Z9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AA9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AB9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AC9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AD9", Cell::value(Value::Number(121.0)));
    set(&mut wb, "AE9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AF9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AG9", Cell::value(Value::Number(111.0)));
    set(&mut wb, "AH9", Cell::value(Value::Number(116.053)));
    set(&mut wb, "AI9", Cell::value(Value::Number(118.779)));
    set(&mut wb, "AJ9", Cell::value(Value::Number(118.482)));
    set(&mut wb, "AK9", Cell::value(Value::Number(108.989)));
    set(&mut wb, "AL9", Cell::value(Value::Number(104.039)));
    set(&mut wb, "AM9", Cell::value(Value::Number(109.309)));
    set(&mut wb, "AN9", Cell::value(Value::Number(120.45)));
    set(&mut wb, "AO9", Cell::value(Value::Number(120.113)));
    set(&mut wb, "AP9", Cell::value(Value::Number(122.985)));
    set(&mut wb, "AQ9", Cell::value(Value::Number(114.82)));
    set(&mut wb, "AR9", Cell::value(Value::Number(110.465)));
    set(&mut wb, "AS9", Cell::value(Value::Number(111.897)));
    set(&mut wb, "AT9", Cell::value(Value::Number(120.253)));
    set(&mut wb, "AU9", Cell::value(Value::Number(118.859)));
    set(&mut wb, "AV9", Cell::value(Value::Number(120.264)));
    set(&mut wb, "AW9", Cell::value(Value::Number(105.267)));
    set(&mut wb, "AX9", Cell::value(Value::Number(105.566)));
    set(&mut wb, "AY9", Cell::value(Value::Number(107.332)));
    set(&mut wb, "BA9", Cell::value(Value::Number(122.901)));
    set(&mut wb, "BB9", Cell::value(Value::Number(122.901)));
    set(&mut wb, "BC9", Cell::value(Value::Number(122.901)));
    set(&mut wb, "BD9", Cell::value(Value::Number(122.901)));
    set(&mut wb, "BE9", Cell::value(Value::Number(122.901)));
    set(&mut wb, "BF9", Cell::value(Value::Number(122.901)));
    set(&mut wb, "BG9", Cell::value(Value::Number(122.901)));
    set(&mut wb, "C10", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,F1:F16,E1:E16,4)"#.into())));
    set(&mut wb, "E10", Cell::value(Value::Number(10.0)));
    set(&mut wb, "F10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "G10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "H10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "I10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "J10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "K10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "L10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "M10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "N10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "O10", Cell::value(Value::Number(131.0)));
    set(&mut wb, "P10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "Q10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "R10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "S10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "T10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "U10", Cell::value(Value::Number(121.0)));
    set(&mut wb, "V10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "W10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "X10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "Y10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "Z10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "AA10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "AB10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "AC10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "AD10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "AE10", Cell::value(Value::Number(136.0)));
    set(&mut wb, "AF10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "AG10", Cell::value(Value::Number(126.0)));
    set(&mut wb, "AH10", Cell::value(Value::Number(106.493)));
    set(&mut wb, "AI10", Cell::value(Value::Number(105.466)));
    set(&mut wb, "AJ10", Cell::value(Value::Number(106.461)));
    set(&mut wb, "AK10", Cell::value(Value::Number(123.261)));
    set(&mut wb, "AL10", Cell::value(Value::Number(119.245)));
    set(&mut wb, "AM10", Cell::value(Value::Number(124.8)));
    set(&mut wb, "AN10", Cell::value(Value::Number(112.728)));
    set(&mut wb, "AO10", Cell::value(Value::Number(119.647)));
    set(&mut wb, "AP10", Cell::value(Value::Number(118.404)));
    set(&mut wb, "AQ10", Cell::value(Value::Number(109.474)));
    set(&mut wb, "AR10", Cell::value(Value::Number(112.375)));
    set(&mut wb, "AS10", Cell::value(Value::Number(109.065)));
    set(&mut wb, "AT10", Cell::value(Value::Number(115.354)));
    set(&mut wb, "AU10", Cell::value(Value::Number(116.31)));
    set(&mut wb, "AV10", Cell::value(Value::Number(112.663)));
    set(&mut wb, "AW10", Cell::value(Value::Number(106.212)));
    set(&mut wb, "AX10", Cell::value(Value::Number(106.22)));
    set(&mut wb, "AY10", Cell::value(Value::Number(102.601)));
    set(&mut wb, "BB10", Cell::value(Value::Number(119.372)));
    set(&mut wb, "BC10", Cell::value(Value::Number(119.372)));
    set(&mut wb, "BD10", Cell::value(Value::Number(119.372)));
    set(&mut wb, "BE10", Cell::value(Value::Number(119.372)));
    set(&mut wb, "BF10", Cell::value(Value::Number(119.372)));
    set(&mut wb, "BG10", Cell::value(Value::Number(119.372)));
    set(&mut wb, "C11", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,F1:F16,E1:E16,4)"#.into())));
    set(&mut wb, "E11", Cell::value(Value::Number(11.0)));
    set(&mut wb, "F11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "G11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "H11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "I11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "J11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "K11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "L11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "M11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "N11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "O11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "P11", Cell::value(Value::Number(124.0)));
    set(&mut wb, "Q11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "R11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "S11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "T11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "U11", Cell::value(Value::Number(114.0)));
    set(&mut wb, "V11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "W11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "X11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "Y11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "Z11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AA11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AB11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AC11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AD11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AE11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AF11", Cell::value(Value::Number(127.0)));
    set(&mut wb, "AG11", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AH11", Cell::value(Value::Number(123.605)));
    set(&mut wb, "AI11", Cell::value(Value::Number(121.452)));
    set(&mut wb, "AJ11", Cell::value(Value::Number(118.199)));
    set(&mut wb, "AK11", Cell::value(Value::Number(114.657)));
    set(&mut wb, "AL11", Cell::value(Value::Number(111.598)));
    set(&mut wb, "AM11", Cell::value(Value::Number(113.044)));
    set(&mut wb, "AN11", Cell::value(Value::Number(107.538)));
    set(&mut wb, "AO11", Cell::value(Value::Number(110.434)));
    set(&mut wb, "AP11", Cell::value(Value::Number(108.174)));
    set(&mut wb, "AQ11", Cell::value(Value::Number(107.569)));
    set(&mut wb, "AR11", Cell::value(Value::Number(109.084)));
    set(&mut wb, "AS11", Cell::value(Value::Number(110.114)));
    set(&mut wb, "AT11", Cell::value(Value::Number(117.27)));
    set(&mut wb, "AU11", Cell::value(Value::Number(115.655)));
    set(&mut wb, "AV11", Cell::value(Value::Number(117.152)));
    set(&mut wb, "AW11", Cell::value(Value::Number(104.7)));
    set(&mut wb, "AX11", Cell::value(Value::Number(107.586)));
    set(&mut wb, "AY11", Cell::value(Value::Number(111.806)));
    set(&mut wb, "BB11", Cell::value(Value::Number(105.221)));
    set(&mut wb, "BC11", Cell::value(Value::Number(105.221)));
    set(&mut wb, "BD11", Cell::value(Value::Number(105.221)));
    set(&mut wb, "BE11", Cell::value(Value::Number(105.221)));
    set(&mut wb, "BF11", Cell::value(Value::Number(105.221)));
    set(&mut wb, "BG11", Cell::value(Value::Number(105.221)));
    set(&mut wb, "C12", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,F1:F16,E1:E16,4)"#.into())));
    set(&mut wb, "E12", Cell::value(Value::Number(12.0)));
    set(&mut wb, "F12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "G12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "H12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "I12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "J12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "K12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "L12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "M12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "N12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "O12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "P12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "Q12", Cell::value(Value::Number(123.0)));
    set(&mut wb, "R12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "S12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "T12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "U12", Cell::value(Value::Number(113.0)));
    set(&mut wb, "V12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "W12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "X12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "Y12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "Z12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AA12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AB12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AC12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AD12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AE12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AF12", Cell::value(Value::Number(117.0)));
    set(&mut wb, "AG12", Cell::value(Value::Number(127.0)));
    set(&mut wb, "AH12", Cell::value(Value::Number(107.882)));
    set(&mut wb, "AI12", Cell::value(Value::Number(110.622)));
    set(&mut wb, "AJ12", Cell::value(Value::Number(112.93)));
    set(&mut wb, "AK12", Cell::value(Value::Number(108.964)));
    set(&mut wb, "AL12", Cell::value(Value::Number(109.447)));
    set(&mut wb, "AM12", Cell::value(Value::Number(111.315)));
    set(&mut wb, "AN12", Cell::value(Value::Number(108.382)));
    set(&mut wb, "AO12", Cell::value(Value::Number(109.989)));
    set(&mut wb, "AP12", Cell::value(Value::Number(109.667)));
    set(&mut wb, "AQ12", Cell::value(Value::Number(109.788)));
    set(&mut wb, "AR12", Cell::value(Value::Number(112.221)));
    set(&mut wb, "AS12", Cell::value(Value::Number(105.994)));
    set(&mut wb, "AT12", Cell::value(Value::Number(112.944)));
    set(&mut wb, "AU12", Cell::value(Value::Number(116.377)));
    set(&mut wb, "AV12", Cell::value(Value::Number(109.723)));
    set(&mut wb, "AW12", Cell::value(Value::Number(106.191)));
    set(&mut wb, "AX12", Cell::value(Value::Number(112.654)));
    set(&mut wb, "AY12", Cell::value(Value::Number(112.912)));
    set(&mut wb, "BB12", Cell::value(Value::Number(105.622)));
    set(&mut wb, "BC12", Cell::value(Value::Number(105.622)));
    set(&mut wb, "BD12", Cell::value(Value::Number(105.622)));
    set(&mut wb, "BE12", Cell::value(Value::Number(105.622)));
    set(&mut wb, "BF12", Cell::value(Value::Number(105.622)));
    set(&mut wb, "BG12", Cell::value(Value::Number(105.622)));
    set(&mut wb, "C13", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,F1:F16,E1:E16,4)"#.into())));
    set(&mut wb, "E13", Cell::value(Value::Number(13.0)));
    set(&mut wb, "F13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "G13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "H13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "I13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "J13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "K13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "L13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "M13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "N13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "O13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "P13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "Q13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "R13", Cell::value(Value::Number(146.0)));
    set(&mut wb, "S13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "T13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "U13", Cell::value(Value::Number(136.0)));
    set(&mut wb, "AH13", Cell::value(Value::Number(122.382)));
    set(&mut wb, "AI13", Cell::value(Value::Number(123.18)));
    set(&mut wb, "AJ13", Cell::value(Value::Number(120.577)));
    set(&mut wb, "AK13", Cell::value(Value::Number(127.588)));
    set(&mut wb, "AL13", Cell::value(Value::Number(127.931)));
    set(&mut wb, "AM13", Cell::value(Value::Number(126.561)));
    set(&mut wb, "AN13", Cell::value(Value::Number(131.203)));
    set(&mut wb, "AO13", Cell::value(Value::Number(126.88)));
    set(&mut wb, "AP13", Cell::value(Value::Number(131.45)));
    set(&mut wb, "AQ13", Cell::value(Value::Number(124.128)));
    set(&mut wb, "AR13", Cell::value(Value::Number(127.026)));
    set(&mut wb, "AS13", Cell::value(Value::Number(129.68)));
    set(&mut wb, "AT13", Cell::value(Value::Number(108.582)));
    set(&mut wb, "AU13", Cell::value(Value::Number(111.711)));
    set(&mut wb, "AV13", Cell::value(Value::Number(108.066)));
    set(&mut wb, "AW13", Cell::value(Value::Number(133.193)));
    set(&mut wb, "AX13", Cell::value(Value::Number(129.712)));
    set(&mut wb, "AY13", Cell::value(Value::Number(136.089)));
    set(&mut wb, "BC13", Cell::value(Value::Number(131.635)));
    set(&mut wb, "BD13", Cell::value(Value::Number(131.635)));
    set(&mut wb, "BE13", Cell::value(Value::Number(131.635)));
    set(&mut wb, "BF13", Cell::value(Value::Number(131.635)));
    set(&mut wb, "BG13", Cell::value(Value::Number(131.635)));
    set(&mut wb, "C14", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,F1:F16,E1:E16,4)"#.into())));
    set(&mut wb, "E14", Cell::value(Value::Number(14.0)));
    set(&mut wb, "F14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "G14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "H14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "I14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "J14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "K14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "L14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "M14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "N14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "O14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "P14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "Q14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "R14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "S14", Cell::value(Value::Number(139.0)));
    set(&mut wb, "T14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "U14", Cell::value(Value::Number(129.0)));
    set(&mut wb, "AH14", Cell::value(Value::Number(114.648)));
    set(&mut wb, "AI14", Cell::value(Value::Number(110.961)));
    set(&mut wb, "AJ14", Cell::value(Value::Number(110.186)));
    set(&mut wb, "AK14", Cell::value(Value::Number(112.918)));
    set(&mut wb, "AL14", Cell::value(Value::Number(118.212)));
    set(&mut wb, "AM14", Cell::value(Value::Number(117.488)));
    set(&mut wb, "AN14", Cell::value(Value::Number(119.442)));
    set(&mut wb, "AO14", Cell::value(Value::Number(118.944)));
    set(&mut wb, "AP14", Cell::value(Value::Number(121.951)));
    set(&mut wb, "AQ14", Cell::value(Value::Number(128.414)));
    set(&mut wb, "AR14", Cell::value(Value::Number(129.176)));
    set(&mut wb, "AS14", Cell::value(Value::Number(125.888)));
    set(&mut wb, "AT14", Cell::value(Value::Number(113.909)));
    set(&mut wb, "AU14", Cell::value(Value::Number(109.215)));
    set(&mut wb, "AV14", Cell::value(Value::Number(111.304)));
    set(&mut wb, "AW14", Cell::value(Value::Number(128.103)));
    set(&mut wb, "AX14", Cell::value(Value::Number(132.296)));
    set(&mut wb, "AY14", Cell::value(Value::Number(128.493)));
    set(&mut wb, "BD14", Cell::value(Value::Number(126.03)));
    set(&mut wb, "BE14", Cell::value(Value::Number(126.03)));
    set(&mut wb, "BF14", Cell::value(Value::Number(126.03)));
    set(&mut wb, "BG14", Cell::value(Value::Number(126.03)));
    set(&mut wb, "C15", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(G1:G16,E1:E16,1,4)"#.into())));
    set(&mut wb, "E15", Cell::value(Value::Number(15.0)));
    set(&mut wb, "F15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "G15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "H15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "I15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "J15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "K15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "L15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "M15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "N15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "O15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "P15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "Q15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "R15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "S15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "T15", Cell::value(Value::Number(132.0)));
    set(&mut wb, "U15", Cell::value(Value::Number(122.0)));
    set(&mut wb, "AH15", Cell::value(Value::Number(129.317)));
    set(&mut wb, "AI15", Cell::value(Value::Number(128.168)));
    set(&mut wb, "AJ15", Cell::value(Value::Number(124.576)));
    set(&mut wb, "AK15", Cell::value(Value::Number(119.93)));
    set(&mut wb, "AL15", Cell::value(Value::Number(114.255)));
    set(&mut wb, "AM15", Cell::value(Value::Number(117.992)));
    set(&mut wb, "AN15", Cell::value(Value::Number(115.78)));
    set(&mut wb, "AO15", Cell::value(Value::Number(111.24)));
    set(&mut wb, "AP15", Cell::value(Value::Number(111.751)));
    set(&mut wb, "AQ15", Cell::value(Value::Number(125.234)));
    set(&mut wb, "AR15", Cell::value(Value::Number(119.935)));
    set(&mut wb, "AS15", Cell::value(Value::Number(122.204)));
    set(&mut wb, "AT15", Cell::value(Value::Number(127.276)));
    set(&mut wb, "AU15", Cell::value(Value::Number(128.053)));
    set(&mut wb, "AV15", Cell::value(Value::Number(131.886)));
    set(&mut wb, "AW15", Cell::value(Value::Number(130.355)));
    set(&mut wb, "AX15", Cell::value(Value::Number(124.76)));
    set(&mut wb, "AY15", Cell::value(Value::Number(124.229)));
    set(&mut wb, "BD15", Cell::value(Value::Number(113.098)));
    set(&mut wb, "BE15", Cell::value(Value::Number(113.098)));
    set(&mut wb, "BF15", Cell::value(Value::Number(113.098)));
    set(&mut wb, "BG15", Cell::value(Value::Number(113.098)));
    set(&mut wb, "C16", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(G1:G16,E1:E16,2,4)"#.into())));
    set(&mut wb, "E16", Cell::value(Value::Number(16.0)));
    set(&mut wb, "F16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "G16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "H16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "I16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "J16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "K16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "L16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "M16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "N16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "O16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "P16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "Q16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "R16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "S16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "T16", Cell::value(Value::Number(121.0)));
    set(&mut wb, "U16", Cell::value(Value::Number(131.0)));
    set(&mut wb, "AH16", Cell::value(Value::Number(120.402)));
    set(&mut wb, "AI16", Cell::value(Value::Number(118.232)));
    set(&mut wb, "AJ16", Cell::value(Value::Number(119.687)));
    set(&mut wb, "AK16", Cell::value(Value::Number(126.744)));
    set(&mut wb, "AL16", Cell::value(Value::Number(128.177)));
    set(&mut wb, "AM16", Cell::value(Value::Number(133.713)));
    set(&mut wb, "AN16", Cell::value(Value::Number(114.186)));
    set(&mut wb, "AO16", Cell::value(Value::Number(111.694)));
    set(&mut wb, "AP16", Cell::value(Value::Number(116.758)));
    set(&mut wb, "AQ16", Cell::value(Value::Number(120.475)));
    set(&mut wb, "AR16", Cell::value(Value::Number(122.675)));
    set(&mut wb, "AS16", Cell::value(Value::Number(120.078)));
    set(&mut wb, "AT16", Cell::value(Value::Number(130.451)));
    set(&mut wb, "AU16", Cell::value(Value::Number(128.761)));
    set(&mut wb, "AV16", Cell::value(Value::Number(130.336)));
    set(&mut wb, "AW16", Cell::value(Value::Number(125.015)));
    set(&mut wb, "AX16", Cell::value(Value::Number(124.58)));
    set(&mut wb, "AY16", Cell::value(Value::Number(126.1)));
    set(&mut wb, "BD16", Cell::value(Value::Number(111.247)));
    set(&mut wb, "BE16", Cell::value(Value::Number(111.247)));
    set(&mut wb, "BF16", Cell::value(Value::Number(111.247)));
    set(&mut wb, "BG16", Cell::value(Value::Number(111.247)));
    set(&mut wb, "C17", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(G1:G16,E1:E16,3,4)"#.into())));
    set(&mut wb, "E17", Cell::value(Value::Number(17.0)));
    set(&mut wb, "AH17", Cell::value(Value::Number(132.405)));
    set(&mut wb, "AI17", Cell::value(Value::Number(128.44)));
    set(&mut wb, "AJ17", Cell::value(Value::Number(130.393)));
    set(&mut wb, "AK17", Cell::value(Value::Number(118.283)));
    set(&mut wb, "AL17", Cell::value(Value::Number(122.378)));
    set(&mut wb, "AM17", Cell::value(Value::Number(120.233)));
    set(&mut wb, "AN17", Cell::value(Value::Number(137.717)));
    set(&mut wb, "AO17", Cell::value(Value::Number(137.046)));
    set(&mut wb, "AP17", Cell::value(Value::Number(138.814)));
    set(&mut wb, "AQ17", Cell::value(Value::Number(115.024)));
    set(&mut wb, "AR17", Cell::value(Value::Number(114.121)));
    set(&mut wb, "AS17", Cell::value(Value::Number(114.018)));
    set(&mut wb, "AT17", Cell::value(Value::Number(122.135)));
    set(&mut wb, "AU17", Cell::value(Value::Number(124.424)));
    set(&mut wb, "AV17", Cell::value(Value::Number(127.403)));
    set(&mut wb, "AW17", Cell::value(Value::Number(122.186)));
    set(&mut wb, "AX17", Cell::value(Value::Number(123.943)));
    set(&mut wb, "AY17", Cell::value(Value::Number(121.113)));
    set(&mut wb, "BE17", Cell::value(Value::Number(139.685)));
    set(&mut wb, "BF17", Cell::value(Value::Number(139.685)));
    set(&mut wb, "BG17", Cell::value(Value::Number(139.685)));
    set(&mut wb, "C18", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(G1:G16,E1:E16,4,4)"#.into())));
    set(&mut wb, "E18", Cell::value(Value::Number(18.0)));
    set(&mut wb, "AH18", Cell::value(Value::Number(119.214)));
    set(&mut wb, "AI18", Cell::value(Value::Number(123.272)));
    set(&mut wb, "AJ18", Cell::value(Value::Number(119.411)));
    set(&mut wb, "AK18", Cell::value(Value::Number(124.456)));
    set(&mut wb, "AL18", Cell::value(Value::Number(121.3)));
    set(&mut wb, "AM18", Cell::value(Value::Number(119.311)));
    set(&mut wb, "AN18", Cell::value(Value::Number(131.74)));
    set(&mut wb, "AO18", Cell::value(Value::Number(125.126)));
    set(&mut wb, "AP18", Cell::value(Value::Number(126.702)));
    set(&mut wb, "AQ18", Cell::value(Value::Number(119.802)));
    set(&mut wb, "AR18", Cell::value(Value::Number(121.265)));
    set(&mut wb, "AS18", Cell::value(Value::Number(115.847)));
    set(&mut wb, "AT18", Cell::value(Value::Number(123.619)));
    set(&mut wb, "AU18", Cell::value(Value::Number(123.38)));
    set(&mut wb, "AV18", Cell::value(Value::Number(122.06)));
    set(&mut wb, "AW18", Cell::value(Value::Number(126.128)));
    set(&mut wb, "AX18", Cell::value(Value::Number(125.833)));
    set(&mut wb, "AY18", Cell::value(Value::Number(126.946)));
    set(&mut wb, "BE18", Cell::value(Value::Number(124.729)));
    set(&mut wb, "BF18", Cell::value(Value::Number(124.729)));
    set(&mut wb, "BG18", Cell::value(Value::Number(124.729)));
    set(&mut wb, "C19", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(G1:G16,E1:E16,5,4)"#.into())));
    set(&mut wb, "E19", Cell::value(Value::Number(19.0)));
    set(&mut wb, "AH19", Cell::value(Value::Number(133.312)));
    set(&mut wb, "AI19", Cell::value(Value::Number(135.676)));
    set(&mut wb, "AJ19", Cell::value(Value::Number(132.01)));
    set(&mut wb, "AK19", Cell::value(Value::Number(136.413)));
    set(&mut wb, "AL19", Cell::value(Value::Number(138.044)));
    set(&mut wb, "AM19", Cell::value(Value::Number(131.398)));
    set(&mut wb, "AN19", Cell::value(Value::Number(123.594)));
    set(&mut wb, "AO19", Cell::value(Value::Number(120.647)));
    set(&mut wb, "AP19", Cell::value(Value::Number(118.761)));
    set(&mut wb, "AQ19", Cell::value(Value::Number(134.598)));
    set(&mut wb, "AR19", Cell::value(Value::Number(136.569)));
    set(&mut wb, "AS19", Cell::value(Value::Number(137.11)));
    set(&mut wb, "AT19", Cell::value(Value::Number(122.965)));
    set(&mut wb, "AU19", Cell::value(Value::Number(125.465)));
    set(&mut wb, "AV19", Cell::value(Value::Number(123.815)));
    set(&mut wb, "AW19", Cell::value(Value::Number(121.367)));
    set(&mut wb, "AX19", Cell::value(Value::Number(122.929)));
    set(&mut wb, "AY19", Cell::value(Value::Number(127.956)));
    set(&mut wb, "BE19", Cell::value(Value::Number(121.074)));
    set(&mut wb, "BF19", Cell::value(Value::Number(121.074)));
    set(&mut wb, "BG19", Cell::value(Value::Number(121.074)));
    set(&mut wb, "C20", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(G1:G16,E1:E16,6,4)"#.into())));
    set(&mut wb, "E20", Cell::value(Value::Number(20.0)));
    set(&mut wb, "AH20", Cell::value(Value::Number(123.504)));
    set(&mut wb, "AI20", Cell::value(Value::Number(121.621)));
    set(&mut wb, "AJ20", Cell::value(Value::Number(119.3)));
    set(&mut wb, "AK20", Cell::value(Value::Number(121.814)));
    set(&mut wb, "AL20", Cell::value(Value::Number(123.217)));
    set(&mut wb, "AM20", Cell::value(Value::Number(124.999)));
    set(&mut wb, "AN20", Cell::value(Value::Number(117.743)));
    set(&mut wb, "AO20", Cell::value(Value::Number(122.781)));
    set(&mut wb, "AP20", Cell::value(Value::Number(121.85)));
    set(&mut wb, "AQ20", Cell::value(Value::Number(132.749)));
    set(&mut wb, "AR20", Cell::value(Value::Number(130.995)));
    set(&mut wb, "AS20", Cell::value(Value::Number(134.477)));
    set(&mut wb, "AT20", Cell::value(Value::Number(125.117)));
    set(&mut wb, "AU20", Cell::value(Value::Number(120.522)));
    set(&mut wb, "AV20", Cell::value(Value::Number(125.643)));
    set(&mut wb, "AW20", Cell::value(Value::Number(124.427)));
    set(&mut wb, "AX20", Cell::value(Value::Number(122.721)));
    set(&mut wb, "AY20", Cell::value(Value::Number(121.025)));
    set(&mut wb, "BE20", Cell::value(Value::Number(122.408)));
    set(&mut wb, "BF20", Cell::value(Value::Number(122.408)));
    set(&mut wb, "BG20", Cell::value(Value::Number(122.408)));
    set(&mut wb, "C21", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(G1:G16,E1:E16,7,4)"#.into())));
    set(&mut wb, "E21", Cell::value(Value::Number(21.0)));
    set(&mut wb, "AH21", Cell::value(Value::Number(134.0)));
    set(&mut wb, "AI21", Cell::value(Value::Number(137.639)));
    set(&mut wb, "AJ21", Cell::value(Value::Number(135.627)));
    set(&mut wb, "AK21", Cell::value(Value::Number(122.931)));
    set(&mut wb, "AL21", Cell::value(Value::Number(122.068)));
    set(&mut wb, "AM21", Cell::value(Value::Number(124.634)));
    set(&mut wb, "AN21", Cell::value(Value::Number(138.839)));
    set(&mut wb, "AO21", Cell::value(Value::Number(140.037)));
    set(&mut wb, "AP21", Cell::value(Value::Number(141.256)));
    set(&mut wb, "AQ21", Cell::value(Value::Number(133.73)));
    set(&mut wb, "AR21", Cell::value(Value::Number(130.431)));
    set(&mut wb, "AS21", Cell::value(Value::Number(133.598)));
    set(&mut wb, "AT21", Cell::value(Value::Number(118.271)));
    set(&mut wb, "AU21", Cell::value(Value::Number(120.821)));
    set(&mut wb, "AV21", Cell::value(Value::Number(123.482)));
    set(&mut wb, "AW21", Cell::value(Value::Number(120.88)));
    set(&mut wb, "AX21", Cell::value(Value::Number(124.727)));
    set(&mut wb, "AY21", Cell::value(Value::Number(124.823)));
    set(&mut wb, "BF21", Cell::value(Value::Number(143.95)));
    set(&mut wb, "BG21", Cell::value(Value::Number(143.95)));
    set(&mut wb, "C22", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(G1:G16,E1:E16,8,4)"#.into())));
    set(&mut wb, "E22", Cell::value(Value::Number(22.0)));
    set(&mut wb, "AH22", Cell::value(Value::Number(127.131)));
    set(&mut wb, "AI22", Cell::value(Value::Number(122.504)));
    set(&mut wb, "AJ22", Cell::value(Value::Number(123.968)));
    set(&mut wb, "AK22", Cell::value(Value::Number(140.614)));
    set(&mut wb, "AL22", Cell::value(Value::Number(139.963)));
    set(&mut wb, "AM22", Cell::value(Value::Number(136.872)));
    set(&mut wb, "AN22", Cell::value(Value::Number(136.436)));
    set(&mut wb, "AO22", Cell::value(Value::Number(130.9)));
    set(&mut wb, "AP22", Cell::value(Value::Number(135.562)));
    set(&mut wb, "AQ22", Cell::value(Value::Number(131.68)));
    set(&mut wb, "AR22", Cell::value(Value::Number(125.378)));
    set(&mut wb, "AS22", Cell::value(Value::Number(126.552)));
    set(&mut wb, "AT22", Cell::value(Value::Number(142.779)));
    set(&mut wb, "AU22", Cell::value(Value::Number(138.218)));
    set(&mut wb, "AV22", Cell::value(Value::Number(141.522)));
    set(&mut wb, "AW22", Cell::value(Value::Number(119.738)));
    set(&mut wb, "AX22", Cell::value(Value::Number(125.88)));
    set(&mut wb, "AY22", Cell::value(Value::Number(121.347)));
    set(&mut wb, "BF22", Cell::value(Value::Number(137.92)));
    set(&mut wb, "BG22", Cell::value(Value::Number(137.92)));
    set(&mut wb, "C23", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,G1:G16,E1:E16,4)"#.into())));
    set(&mut wb, "E23", Cell::value(Value::Number(23.0)));
    set(&mut wb, "AH23", Cell::value(Value::Number(140.73)));
    set(&mut wb, "AI23", Cell::value(Value::Number(139.862)));
    set(&mut wb, "AJ23", Cell::value(Value::Number(138.017)));
    set(&mut wb, "AK23", Cell::value(Value::Number(127.263)));
    set(&mut wb, "AL23", Cell::value(Value::Number(133.901)));
    set(&mut wb, "AM23", Cell::value(Value::Number(131.239)));
    set(&mut wb, "AN23", Cell::value(Value::Number(130.379)));
    set(&mut wb, "AO23", Cell::value(Value::Number(123.996)));
    set(&mut wb, "AP23", Cell::value(Value::Number(124.12)));
    set(&mut wb, "AQ23", Cell::value(Value::Number(128.915)));
    set(&mut wb, "AR23", Cell::value(Value::Number(125.463)));
    set(&mut wb, "AS23", Cell::value(Value::Number(130.545)));
    set(&mut wb, "AT23", Cell::value(Value::Number(142.42)));
    set(&mut wb, "AU23", Cell::value(Value::Number(139.61)));
    set(&mut wb, "AV23", Cell::value(Value::Number(138.676)));
    set(&mut wb, "AW23", Cell::value(Value::Number(122.005)));
    set(&mut wb, "AX23", Cell::value(Value::Number(123.678)));
    set(&mut wb, "AY23", Cell::value(Value::Number(127.177)));
    set(&mut wb, "BF23", Cell::value(Value::Number(127.532)));
    set(&mut wb, "BG23", Cell::value(Value::Number(127.532)));
    set(&mut wb, "C24", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,G1:G16,E1:E16,4)"#.into())));
    set(&mut wb, "E24", Cell::value(Value::Number(24.0)));
    set(&mut wb, "AH24", Cell::value(Value::Number(132.336)));
    set(&mut wb, "AI24", Cell::value(Value::Number(128.893)));
    set(&mut wb, "AJ24", Cell::value(Value::Number(125.481)));
    set(&mut wb, "AK24", Cell::value(Value::Number(132.773)));
    set(&mut wb, "AL24", Cell::value(Value::Number(128.952)));
    set(&mut wb, "AM24", Cell::value(Value::Number(132.874)));
    set(&mut wb, "AN24", Cell::value(Value::Number(126.223)));
    set(&mut wb, "AO24", Cell::value(Value::Number(127.665)));
    set(&mut wb, "AP24", Cell::value(Value::Number(129.005)));
    set(&mut wb, "AQ24", Cell::value(Value::Number(127.347)));
    set(&mut wb, "AR24", Cell::value(Value::Number(123.243)));
    set(&mut wb, "AS24", Cell::value(Value::Number(123.858)));
    set(&mut wb, "AT24", Cell::value(Value::Number(137.116)));
    set(&mut wb, "AU24", Cell::value(Value::Number(135.868)));
    set(&mut wb, "AV24", Cell::value(Value::Number(136.037)));
    set(&mut wb, "AW24", Cell::value(Value::Number(124.783)));
    set(&mut wb, "AX24", Cell::value(Value::Number(130.172)));
    set(&mut wb, "AY24", Cell::value(Value::Number(130.848)));
    set(&mut wb, "BF24", Cell::value(Value::Number(127.017)));
    set(&mut wb, "BG24", Cell::value(Value::Number(127.017)));
    set(&mut wb, "C25", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,G1:G16,E1:E16,4)"#.into())));
    set(&mut wb, "E25", Cell::value(Value::Number(25.0)));
    set(&mut wb, "AW25", Cell::value(Value::Number(153.05)));
    set(&mut wb, "AX25", Cell::value(Value::Number(148.891)));
    set(&mut wb, "AY25", Cell::value(Value::Number(152.254)));
    set(&mut wb, "BG25", Cell::value(Value::Number(144.008)));
    set(&mut wb, "C26", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,G1:G16,E1:E16,4)"#.into())));
    set(&mut wb, "E26", Cell::value(Value::Number(26.0)));
    set(&mut wb, "AW26", Cell::value(Value::Number(148.209)));
    set(&mut wb, "AX26", Cell::value(Value::Number(150.121)));
    set(&mut wb, "AY26", Cell::value(Value::Number(150.639)));
    set(&mut wb, "BG26", Cell::value(Value::Number(137.39)));
    set(&mut wb, "C27", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,G1:G16,E1:E16,4)"#.into())));
    set(&mut wb, "E27", Cell::value(Value::Number(27.0)));
    set(&mut wb, "AW27", Cell::value(Value::Number(145.352)));
    set(&mut wb, "AX27", Cell::value(Value::Number(144.357)));
    set(&mut wb, "AY27", Cell::value(Value::Number(142.725)));
    set(&mut wb, "BG27", Cell::value(Value::Number(133.048)));
    set(&mut wb, "C28", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,G1:G16,E1:E16,4)"#.into())));
    set(&mut wb, "E28", Cell::value(Value::Number(28.0)));
    set(&mut wb, "AW28", Cell::value(Value::Number(142.268)));
    set(&mut wb, "AX28", Cell::value(Value::Number(146.567)));
    set(&mut wb, "AY28", Cell::value(Value::Number(147.463)));
    set(&mut wb, "BG28", Cell::value(Value::Number(134.15)));
    set(&mut wb, "C29", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(H1:H16,E1:E16,1,4)"#.into())));
    set(&mut wb, "E29", Cell::value(Value::Number(29.0)));
    set(&mut wb, "AW29", Cell::value(Value::Number(141.118)));
    set(&mut wb, "AX29", Cell::value(Value::Number(145.794)));
    set(&mut wb, "AY29", Cell::value(Value::Number(144.658)));
    set(&mut wb, "BG29", Cell::value(Value::Number(153.88)));
    set(&mut wb, "C30", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(H1:H16,E1:E16,2,4)"#.into())));
    set(&mut wb, "E30", Cell::value(Value::Number(30.0)));
    set(&mut wb, "AW30", Cell::value(Value::Number(143.96)));
    set(&mut wb, "AX30", Cell::value(Value::Number(145.429)));
    set(&mut wb, "AY30", Cell::value(Value::Number(142.858)));
    set(&mut wb, "BG30", Cell::value(Value::Number(145.533)));
    set(&mut wb, "C31", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(H1:H16,E1:E16,3,4)"#.into())));
    set(&mut wb, "E31", Cell::value(Value::Number(31.0)));
    set(&mut wb, "AW31", Cell::value(Value::Number(140.609)));
    set(&mut wb, "AX31", Cell::value(Value::Number(143.939)));
    set(&mut wb, "AY31", Cell::value(Value::Number(139.23)));
    set(&mut wb, "BG31", Cell::value(Value::Number(139.592)));
    set(&mut wb, "C32", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(H1:H16,E1:E16,4,4)"#.into())));
    set(&mut wb, "E32", Cell::value(Value::Number(32.0)));
    set(&mut wb, "AW32", Cell::value(Value::Number(137.926)));
    set(&mut wb, "AX32", Cell::value(Value::Number(142.719)));
    set(&mut wb, "AY32", Cell::value(Value::Number(141.497)));
    set(&mut wb, "BG32", Cell::value(Value::Number(141.154)));
    set(&mut wb, "C33", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(H1:H16,E1:E16,5,4)"#.into())));
    set(&mut wb, "E33", Cell::value(Value::Number(33.0)));
    set(&mut wb, "AW33", Cell::value(Value::Number(138.954)));
    set(&mut wb, "AX33", Cell::value(Value::Number(137.549)));
    set(&mut wb, "AY33", Cell::value(Value::Number(139.895)));
    set(&mut wb, "C34", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(H1:H16,E1:E16,6,4)"#.into())));
    set(&mut wb, "E34", Cell::value(Value::Number(34.0)));
    set(&mut wb, "AW34", Cell::value(Value::Number(139.232)));
    set(&mut wb, "AX34", Cell::value(Value::Number(143.53)));
    set(&mut wb, "AY34", Cell::value(Value::Number(141.535)));
    set(&mut wb, "C35", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(H1:H16,E1:E16,7,4)"#.into())));
    set(&mut wb, "E35", Cell::value(Value::Number(35.0)));
    set(&mut wb, "AW35", Cell::value(Value::Number(144.576)));
    set(&mut wb, "AX35", Cell::value(Value::Number(141.796)));
    set(&mut wb, "AY35", Cell::value(Value::Number(141.942)));
    set(&mut wb, "C36", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(H1:H16,E1:E16,8,4)"#.into())));
    set(&mut wb, "E36", Cell::value(Value::Number(36.0)));
    set(&mut wb, "AW36", Cell::value(Value::Number(148.427)));
    set(&mut wb, "AX36", Cell::value(Value::Number(146.743)));
    set(&mut wb, "AY36", Cell::value(Value::Number(143.542)));
    set(&mut wb, "C37", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,H1:H16,E1:E16,4)"#.into())));
    set(&mut wb, "E37", Cell::value(Value::Number(37.0)));
    set(&mut wb, "C38", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,H1:H16,E1:E16,4)"#.into())));
    set(&mut wb, "E38", Cell::value(Value::Number(38.0)));
    set(&mut wb, "C39", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,H1:H16,E1:E16,4)"#.into())));
    set(&mut wb, "E39", Cell::value(Value::Number(39.0)));
    set(&mut wb, "C40", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,H1:H16,E1:E16,4)"#.into())));
    set(&mut wb, "E40", Cell::value(Value::Number(40.0)));
    set(&mut wb, "C41", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,H1:H16,E1:E16,4)"#.into())));
    set(&mut wb, "C42", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,H1:H16,E1:E16,4)"#.into())));
    set(&mut wb, "C43", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(I1:I16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C44", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(I1:I16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C45", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(I1:I16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C46", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(I1:I16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C47", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(I1:I16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C48", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(I1:I16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C49", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(I1:I16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C50", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(I1:I16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C51", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,I1:I16,E1:E16,4)"#.into())));
    set(&mut wb, "C52", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,I1:I16,E1:E16,4)"#.into())));
    set(&mut wb, "C53", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,I1:I16,E1:E16,4)"#.into())));
    set(&mut wb, "C54", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,I1:I16,E1:E16,4)"#.into())));
    set(&mut wb, "C55", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,I1:I16,E1:E16,4)"#.into())));
    set(&mut wb, "C56", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,I1:I16,E1:E16,4)"#.into())));
    set(&mut wb, "C57", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(J1:J16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C58", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(J1:J16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C59", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(J1:J16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C60", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(J1:J16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C61", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(J1:J16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C62", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(J1:J16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C63", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(J1:J16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C64", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(J1:J16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C65", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,J1:J16,E1:E16,4)"#.into())));
    set(&mut wb, "C66", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,J1:J16,E1:E16,4)"#.into())));
    set(&mut wb, "C67", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,J1:J16,E1:E16,4)"#.into())));
    set(&mut wb, "C68", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,J1:J16,E1:E16,4)"#.into())));
    set(&mut wb, "C69", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,J1:J16,E1:E16,4)"#.into())));
    set(&mut wb, "C70", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,J1:J16,E1:E16,4)"#.into())));
    set(&mut wb, "C71", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(K1:K16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C72", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(K1:K16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C73", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(K1:K16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C74", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(K1:K16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C75", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(K1:K16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C76", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(K1:K16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C77", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(K1:K16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C78", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(K1:K16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C79", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,K1:K16,E1:E16,4)"#.into())));
    set(&mut wb, "C80", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,K1:K16,E1:E16,4)"#.into())));
    set(&mut wb, "C81", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,K1:K16,E1:E16,4)"#.into())));
    set(&mut wb, "C82", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,K1:K16,E1:E16,4)"#.into())));
    set(&mut wb, "C83", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,K1:K16,E1:E16,4)"#.into())));
    set(&mut wb, "C84", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,K1:K16,E1:E16,4)"#.into())));
    set(&mut wb, "C85", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(L1:L16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C86", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(L1:L16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C87", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(L1:L16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C88", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(L1:L16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C89", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(L1:L16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C90", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(L1:L16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C91", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(L1:L16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C92", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(L1:L16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C93", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,L1:L16,E1:E16,4)"#.into())));
    set(&mut wb, "C94", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,L1:L16,E1:E16,4)"#.into())));
    set(&mut wb, "C95", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,L1:L16,E1:E16,4)"#.into())));
    set(&mut wb, "C96", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,L1:L16,E1:E16,4)"#.into())));
    set(&mut wb, "C97", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,L1:L16,E1:E16,4)"#.into())));
    set(&mut wb, "C98", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,L1:L16,E1:E16,4)"#.into())));
    set(&mut wb, "C99", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(M1:M16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C100", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(M1:M16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C101", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(M1:M16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C102", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(M1:M16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C103", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(M1:M16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C104", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(M1:M16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C105", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(M1:M16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C106", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(M1:M16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C107", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,M1:M16,E1:E16,4)"#.into())));
    set(&mut wb, "C108", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,M1:M16,E1:E16,4)"#.into())));
    set(&mut wb, "C109", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,M1:M16,E1:E16,4)"#.into())));
    set(&mut wb, "C110", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,M1:M16,E1:E16,4)"#.into())));
    set(&mut wb, "C111", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,M1:M16,E1:E16,4)"#.into())));
    set(&mut wb, "C112", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,M1:M16,E1:E16,4)"#.into())));
    set(&mut wb, "C113", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(N1:N16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C114", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(N1:N16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C115", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(N1:N16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C116", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(N1:N16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C117", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(N1:N16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C118", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(N1:N16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C119", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(N1:N16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C120", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(N1:N16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C121", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,N1:N16,E1:E16,4)"#.into())));
    set(&mut wb, "C122", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,N1:N16,E1:E16,4)"#.into())));
    set(&mut wb, "C123", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,N1:N16,E1:E16,4)"#.into())));
    set(&mut wb, "C124", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,N1:N16,E1:E16,4)"#.into())));
    set(&mut wb, "C125", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,N1:N16,E1:E16,4)"#.into())));
    set(&mut wb, "C126", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,N1:N16,E1:E16,4)"#.into())));
    set(&mut wb, "C127", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(O1:O16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C128", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(O1:O16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C129", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(O1:O16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C130", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(O1:O16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C131", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(O1:O16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C132", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(O1:O16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C133", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(O1:O16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C134", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(O1:O16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C135", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,O1:O16,E1:E16,4)"#.into())));
    set(&mut wb, "C136", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,O1:O16,E1:E16,4)"#.into())));
    set(&mut wb, "C137", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,O1:O16,E1:E16,4)"#.into())));
    set(&mut wb, "C138", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,O1:O16,E1:E16,4)"#.into())));
    set(&mut wb, "C139", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,O1:O16,E1:E16,4)"#.into())));
    set(&mut wb, "C140", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,O1:O16,E1:E16,4)"#.into())));
    set(&mut wb, "C141", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(P1:P16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C142", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(P1:P16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C143", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(P1:P16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C144", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(P1:P16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C145", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(P1:P16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C146", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(P1:P16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C147", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(P1:P16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C148", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(P1:P16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C149", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,P1:P16,E1:E16,4)"#.into())));
    set(&mut wb, "C150", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,P1:P16,E1:E16,4)"#.into())));
    set(&mut wb, "C151", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,P1:P16,E1:E16,4)"#.into())));
    set(&mut wb, "C152", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,P1:P16,E1:E16,4)"#.into())));
    set(&mut wb, "C153", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,P1:P16,E1:E16,4)"#.into())));
    set(&mut wb, "C154", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,P1:P16,E1:E16,4)"#.into())));
    set(&mut wb, "C155", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Q1:Q16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C156", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Q1:Q16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C157", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Q1:Q16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C158", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Q1:Q16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C159", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Q1:Q16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C160", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Q1:Q16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C161", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Q1:Q16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C162", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Q1:Q16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C163", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,Q1:Q16,E1:E16,4)"#.into())));
    set(&mut wb, "C164", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,Q1:Q16,E1:E16,4)"#.into())));
    set(&mut wb, "C165", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,Q1:Q16,E1:E16,4)"#.into())));
    set(&mut wb, "C166", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,Q1:Q16,E1:E16,4)"#.into())));
    set(&mut wb, "C167", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,Q1:Q16,E1:E16,4)"#.into())));
    set(&mut wb, "C168", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,Q1:Q16,E1:E16,4)"#.into())));
    set(&mut wb, "C169", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(R1:R16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C170", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(R1:R16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C171", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(R1:R16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C172", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(R1:R16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C173", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(R1:R16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C174", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(R1:R16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C175", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(R1:R16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C176", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(R1:R16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C177", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,R1:R16,E1:E16,4)"#.into())));
    set(&mut wb, "C178", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,R1:R16,E1:E16,4)"#.into())));
    set(&mut wb, "C179", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,R1:R16,E1:E16,4)"#.into())));
    set(&mut wb, "C180", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,R1:R16,E1:E16,4)"#.into())));
    set(&mut wb, "C181", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,R1:R16,E1:E16,4)"#.into())));
    set(&mut wb, "C182", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,R1:R16,E1:E16,4)"#.into())));
    set(&mut wb, "C183", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(S1:S16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C184", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(S1:S16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C185", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(S1:S16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C186", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(S1:S16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C187", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(S1:S16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C188", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(S1:S16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C189", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(S1:S16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C190", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(S1:S16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C191", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,S1:S16,E1:E16,4)"#.into())));
    set(&mut wb, "C192", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,S1:S16,E1:E16,4)"#.into())));
    set(&mut wb, "C193", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,S1:S16,E1:E16,4)"#.into())));
    set(&mut wb, "C194", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,S1:S16,E1:E16,4)"#.into())));
    set(&mut wb, "C195", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,S1:S16,E1:E16,4)"#.into())));
    set(&mut wb, "C196", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,S1:S16,E1:E16,4)"#.into())));
    set(&mut wb, "C197", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(T1:T16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C198", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(T1:T16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C199", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(T1:T16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C200", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(T1:T16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C201", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(T1:T16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C202", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(T1:T16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C203", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(T1:T16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C204", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(T1:T16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C205", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,T1:T16,E1:E16,4)"#.into())));
    set(&mut wb, "C206", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,T1:T16,E1:E16,4)"#.into())));
    set(&mut wb, "C207", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,T1:T16,E1:E16,4)"#.into())));
    set(&mut wb, "C208", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,T1:T16,E1:E16,4)"#.into())));
    set(&mut wb, "C209", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,T1:T16,E1:E16,4)"#.into())));
    set(&mut wb, "C210", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,T1:T16,E1:E16,4)"#.into())));
    set(&mut wb, "C211", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(U1:U16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C212", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(U1:U16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C213", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(U1:U16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C214", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(U1:U16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C215", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(U1:U16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C216", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(U1:U16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C217", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(U1:U16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C218", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(U1:U16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C219", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,U1:U16,E1:E16,4)"#.into())));
    set(&mut wb, "C220", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,U1:U16,E1:E16,4)"#.into())));
    set(&mut wb, "C221", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,U1:U16,E1:E16,4)"#.into())));
    set(&mut wb, "C222", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,U1:U16,E1:E16,4)"#.into())));
    set(&mut wb, "C223", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,U1:U16,E1:E16,4)"#.into())));
    set(&mut wb, "C224", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,U1:U16,E1:E16,4)"#.into())));
    set(&mut wb, "C225", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(V1:V12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C226", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(V1:V12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C227", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(V1:V12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C228", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(V1:V12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C229", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(V1:V12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C230", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(V1:V12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C231", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(V1:V12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C232", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(V1:V12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C233", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,V1:V12,E1:E12,3)"#.into())));
    set(&mut wb, "C234", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,V1:V12,E1:E12,3)"#.into())));
    set(&mut wb, "C235", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,V1:V12,E1:E12,3)"#.into())));
    set(&mut wb, "C236", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,V1:V12,E1:E12,3)"#.into())));
    set(&mut wb, "C237", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,V1:V12,E1:E12,3)"#.into())));
    set(&mut wb, "C238", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,V1:V12,E1:E12,3)"#.into())));
    set(&mut wb, "C239", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(W1:W12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C240", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(W1:W12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C241", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(W1:W12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C242", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(W1:W12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C243", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(W1:W12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C244", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(W1:W12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C245", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(W1:W12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C246", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(W1:W12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C247", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,W1:W12,E1:E12,3)"#.into())));
    set(&mut wb, "C248", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,W1:W12,E1:E12,3)"#.into())));
    set(&mut wb, "C249", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,W1:W12,E1:E12,3)"#.into())));
    set(&mut wb, "C250", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,W1:W12,E1:E12,3)"#.into())));
    set(&mut wb, "C251", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,W1:W12,E1:E12,3)"#.into())));
    set(&mut wb, "C252", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,W1:W12,E1:E12,3)"#.into())));
    set(&mut wb, "C253", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(X1:X12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C254", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(X1:X12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C255", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(X1:X12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C256", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(X1:X12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C257", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(X1:X12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C258", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(X1:X12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C259", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(X1:X12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C260", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(X1:X12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C261", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,X1:X12,E1:E12,3)"#.into())));
    set(&mut wb, "C262", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,X1:X12,E1:E12,3)"#.into())));
    set(&mut wb, "C263", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,X1:X12,E1:E12,3)"#.into())));
    set(&mut wb, "C264", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,X1:X12,E1:E12,3)"#.into())));
    set(&mut wb, "C265", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,X1:X12,E1:E12,3)"#.into())));
    set(&mut wb, "C266", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,X1:X12,E1:E12,3)"#.into())));
    set(&mut wb, "C267", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Y1:Y12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C268", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Y1:Y12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C269", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Y1:Y12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C270", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Y1:Y12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C271", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Y1:Y12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C272", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Y1:Y12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C273", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Y1:Y12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C274", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Y1:Y12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C275", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,Y1:Y12,E1:E12,3)"#.into())));
    set(&mut wb, "C276", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,Y1:Y12,E1:E12,3)"#.into())));
    set(&mut wb, "C277", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,Y1:Y12,E1:E12,3)"#.into())));
    set(&mut wb, "C278", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,Y1:Y12,E1:E12,3)"#.into())));
    set(&mut wb, "C279", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,Y1:Y12,E1:E12,3)"#.into())));
    set(&mut wb, "C280", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,Y1:Y12,E1:E12,3)"#.into())));
    set(&mut wb, "C281", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Z1:Z12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C282", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Z1:Z12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C283", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Z1:Z12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C284", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Z1:Z12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C285", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Z1:Z12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C286", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Z1:Z12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C287", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Z1:Z12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C288", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(Z1:Z12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C289", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,Z1:Z12,E1:E12,3)"#.into())));
    set(&mut wb, "C290", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,Z1:Z12,E1:E12,3)"#.into())));
    set(&mut wb, "C291", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,Z1:Z12,E1:E12,3)"#.into())));
    set(&mut wb, "C292", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,Z1:Z12,E1:E12,3)"#.into())));
    set(&mut wb, "C293", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,Z1:Z12,E1:E12,3)"#.into())));
    set(&mut wb, "C294", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,Z1:Z12,E1:E12,3)"#.into())));
    set(&mut wb, "C295", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AA1:AA12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C296", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AA1:AA12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C297", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AA1:AA12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C298", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AA1:AA12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C299", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AA1:AA12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C300", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AA1:AA12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C301", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AA1:AA12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C302", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AA1:AA12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C303", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,AA1:AA12,E1:E12,3)"#.into())));
    set(&mut wb, "C304", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,AA1:AA12,E1:E12,3)"#.into())));
    set(&mut wb, "C305", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,AA1:AA12,E1:E12,3)"#.into())));
    set(&mut wb, "C306", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AA1:AA12,E1:E12,3)"#.into())));
    set(&mut wb, "C307", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AA1:AA12,E1:E12,3)"#.into())));
    set(&mut wb, "C308", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AA1:AA12,E1:E12,3)"#.into())));
    set(&mut wb, "C309", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AB1:AB12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C310", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AB1:AB12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C311", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AB1:AB12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C312", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AB1:AB12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C313", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AB1:AB12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C314", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AB1:AB12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C315", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AB1:AB12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C316", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AB1:AB12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C317", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,AB1:AB12,E1:E12,3)"#.into())));
    set(&mut wb, "C318", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,AB1:AB12,E1:E12,3)"#.into())));
    set(&mut wb, "C319", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,AB1:AB12,E1:E12,3)"#.into())));
    set(&mut wb, "C320", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AB1:AB12,E1:E12,3)"#.into())));
    set(&mut wb, "C321", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AB1:AB12,E1:E12,3)"#.into())));
    set(&mut wb, "C322", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AB1:AB12,E1:E12,3)"#.into())));
    set(&mut wb, "C323", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AC1:AC12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C324", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AC1:AC12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C325", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AC1:AC12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C326", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AC1:AC12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C327", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AC1:AC12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C328", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AC1:AC12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C329", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AC1:AC12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C330", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AC1:AC12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C331", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,AC1:AC12,E1:E12,3)"#.into())));
    set(&mut wb, "C332", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,AC1:AC12,E1:E12,3)"#.into())));
    set(&mut wb, "C333", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,AC1:AC12,E1:E12,3)"#.into())));
    set(&mut wb, "C334", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AC1:AC12,E1:E12,3)"#.into())));
    set(&mut wb, "C335", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AC1:AC12,E1:E12,3)"#.into())));
    set(&mut wb, "C336", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AC1:AC12,E1:E12,3)"#.into())));
    set(&mut wb, "C337", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AD1:AD12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C338", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AD1:AD12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C339", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AD1:AD12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C340", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AD1:AD12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C341", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AD1:AD12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C342", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AD1:AD12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C343", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AD1:AD12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C344", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AD1:AD12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C345", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,AD1:AD12,E1:E12,3)"#.into())));
    set(&mut wb, "C346", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,AD1:AD12,E1:E12,3)"#.into())));
    set(&mut wb, "C347", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,AD1:AD12,E1:E12,3)"#.into())));
    set(&mut wb, "C348", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AD1:AD12,E1:E12,3)"#.into())));
    set(&mut wb, "C349", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AD1:AD12,E1:E12,3)"#.into())));
    set(&mut wb, "C350", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AD1:AD12,E1:E12,3)"#.into())));
    set(&mut wb, "C351", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AE1:AE12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C352", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AE1:AE12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C353", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AE1:AE12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C354", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AE1:AE12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C355", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AE1:AE12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C356", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AE1:AE12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C357", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AE1:AE12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C358", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AE1:AE12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C359", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,AE1:AE12,E1:E12,3)"#.into())));
    set(&mut wb, "C360", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,AE1:AE12,E1:E12,3)"#.into())));
    set(&mut wb, "C361", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,AE1:AE12,E1:E12,3)"#.into())));
    set(&mut wb, "C362", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AE1:AE12,E1:E12,3)"#.into())));
    set(&mut wb, "C363", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AE1:AE12,E1:E12,3)"#.into())));
    set(&mut wb, "C364", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AE1:AE12,E1:E12,3)"#.into())));
    set(&mut wb, "C365", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AF1:AF12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C366", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AF1:AF12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C367", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AF1:AF12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C368", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AF1:AF12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C369", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AF1:AF12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C370", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AF1:AF12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C371", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AF1:AF12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C372", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AF1:AF12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C373", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,AF1:AF12,E1:E12,3)"#.into())));
    set(&mut wb, "C374", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,AF1:AF12,E1:E12,3)"#.into())));
    set(&mut wb, "C375", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,AF1:AF12,E1:E12,3)"#.into())));
    set(&mut wb, "C376", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AF1:AF12,E1:E12,3)"#.into())));
    set(&mut wb, "C377", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AF1:AF12,E1:E12,3)"#.into())));
    set(&mut wb, "C378", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AF1:AF12,E1:E12,3)"#.into())));
    set(&mut wb, "C379", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AG1:AG12,E1:E12,1,3)"#.into())));
    set(&mut wb, "C380", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AG1:AG12,E1:E12,2,3)"#.into())));
    set(&mut wb, "C381", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AG1:AG12,E1:E12,3,3)"#.into())));
    set(&mut wb, "C382", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AG1:AG12,E1:E12,4,3)"#.into())));
    set(&mut wb, "C383", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AG1:AG12,E1:E12,5,3)"#.into())));
    set(&mut wb, "C384", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AG1:AG12,E1:E12,6,3)"#.into())));
    set(&mut wb, "C385", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AG1:AG12,E1:E12,7,3)"#.into())));
    set(&mut wb, "C386", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AG1:AG12,E1:E12,8,3)"#.into())));
    set(&mut wb, "C387", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,AG1:AG12,E1:E12,3)"#.into())));
    set(&mut wb, "C388", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,AG1:AG12,E1:E12,3)"#.into())));
    set(&mut wb, "C389", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+3,AG1:AG12,E1:E12,3)"#.into())));
    set(&mut wb, "C390", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AG1:AG12,E1:E12,3)"#.into())));
    set(&mut wb, "C391", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AG1:AG12,E1:E12,3)"#.into())));
    set(&mut wb, "C392", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AG1:AG12,E1:E12,3)"#.into())));
    set(&mut wb, "C393", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AH1:AH24,E1:E24,1,2)"#.into())));
    set(&mut wb, "C394", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AH1:AH24,E1:E24,2,2)"#.into())));
    set(&mut wb, "C395", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AH1:AH24,E1:E24,3,2)"#.into())));
    set(&mut wb, "C396", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AH1:AH24,E1:E24,4,2)"#.into())));
    set(&mut wb, "C397", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AH1:AH24,E1:E24,5,2)"#.into())));
    set(&mut wb, "C398", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AH1:AH24,E1:E24,6,2)"#.into())));
    set(&mut wb, "C399", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AH1:AH24,E1:E24,7,2)"#.into())));
    set(&mut wb, "C400", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AH1:AH24,E1:E24,8,2)"#.into())));
    set(&mut wb, "C401", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AH1:AH24,E1:E24,2)"#.into())));
    set(&mut wb, "C402", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AH1:AH24,E1:E24,2)"#.into())));
    set(&mut wb, "C403", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AH1:AH24,E1:E24,2)"#.into())));
    set(&mut wb, "C404", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AH1:AH24,E1:E24,2)"#.into())));
    set(&mut wb, "C405", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AH1:AH24,E1:E24,2)"#.into())));
    set(&mut wb, "C406", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(3,AH1:AH24,E1:E24,2)"#.into())));
    set(&mut wb, "C407", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AI1:AI24,E1:E24,1,2)"#.into())));
    set(&mut wb, "C408", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AI1:AI24,E1:E24,2,2)"#.into())));
    set(&mut wb, "C409", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AI1:AI24,E1:E24,3,2)"#.into())));
    set(&mut wb, "C410", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AI1:AI24,E1:E24,4,2)"#.into())));
    set(&mut wb, "C411", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AI1:AI24,E1:E24,5,2)"#.into())));
    set(&mut wb, "C412", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AI1:AI24,E1:E24,6,2)"#.into())));
    set(&mut wb, "C413", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AI1:AI24,E1:E24,7,2)"#.into())));
    set(&mut wb, "C414", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AI1:AI24,E1:E24,8,2)"#.into())));
    set(&mut wb, "C415", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AI1:AI24,E1:E24,2)"#.into())));
    set(&mut wb, "C416", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AI1:AI24,E1:E24,2)"#.into())));
    set(&mut wb, "C417", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AI1:AI24,E1:E24,2)"#.into())));
    set(&mut wb, "C418", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AI1:AI24,E1:E24,2)"#.into())));
    set(&mut wb, "C419", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AI1:AI24,E1:E24,2)"#.into())));
    set(&mut wb, "C420", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(3,AI1:AI24,E1:E24,2)"#.into())));
    set(&mut wb, "C421", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,1,2)"#.into())));
    set(&mut wb, "C422", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,2,2)"#.into())));
    set(&mut wb, "C423", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,3,2)"#.into())));
    set(&mut wb, "C424", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,4,2)"#.into())));
    set(&mut wb, "C425", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,5,2)"#.into())));
    set(&mut wb, "C426", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,6,2)"#.into())));
    set(&mut wb, "C427", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,7,2)"#.into())));
    set(&mut wb, "C428", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,8,2)"#.into())));
    set(&mut wb, "C429", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AJ1:AJ24,E1:E24,2)"#.into())));
    set(&mut wb, "C430", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AJ1:AJ24,E1:E24,2)"#.into())));
    set(&mut wb, "C431", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AJ1:AJ24,E1:E24,2)"#.into())));
    set(&mut wb, "C432", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AJ1:AJ24,E1:E24,2)"#.into())));
    set(&mut wb, "C433", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AJ1:AJ24,E1:E24,2)"#.into())));
    set(&mut wb, "C434", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(3,AJ1:AJ24,E1:E24,2)"#.into())));
    set(&mut wb, "C435", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AK1:AK24,E1:E24,1,3)"#.into())));
    set(&mut wb, "C436", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AK1:AK24,E1:E24,2,3)"#.into())));
    set(&mut wb, "C437", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AK1:AK24,E1:E24,3,3)"#.into())));
    set(&mut wb, "C438", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AK1:AK24,E1:E24,4,3)"#.into())));
    set(&mut wb, "C439", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AK1:AK24,E1:E24,5,3)"#.into())));
    set(&mut wb, "C440", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AK1:AK24,E1:E24,6,3)"#.into())));
    set(&mut wb, "C441", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AK1:AK24,E1:E24,7,3)"#.into())));
    set(&mut wb, "C442", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AK1:AK24,E1:E24,8,3)"#.into())));
    set(&mut wb, "C443", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AK1:AK24,E1:E24,3)"#.into())));
    set(&mut wb, "C444", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AK1:AK24,E1:E24,3)"#.into())));
    set(&mut wb, "C445", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+3,AK1:AK24,E1:E24,3)"#.into())));
    set(&mut wb, "C446", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AK1:AK24,E1:E24,3)"#.into())));
    set(&mut wb, "C447", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AK1:AK24,E1:E24,3)"#.into())));
    set(&mut wb, "C448", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AK1:AK24,E1:E24,3)"#.into())));
    set(&mut wb, "C449", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AL1:AL24,E1:E24,1,3)"#.into())));
    set(&mut wb, "C450", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AL1:AL24,E1:E24,2,3)"#.into())));
    set(&mut wb, "C451", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AL1:AL24,E1:E24,3,3)"#.into())));
    set(&mut wb, "C452", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AL1:AL24,E1:E24,4,3)"#.into())));
    set(&mut wb, "C453", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AL1:AL24,E1:E24,5,3)"#.into())));
    set(&mut wb, "C454", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AL1:AL24,E1:E24,6,3)"#.into())));
    set(&mut wb, "C455", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AL1:AL24,E1:E24,7,3)"#.into())));
    set(&mut wb, "C456", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AL1:AL24,E1:E24,8,3)"#.into())));
    set(&mut wb, "C457", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AL1:AL24,E1:E24,3)"#.into())));
    set(&mut wb, "C458", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AL1:AL24,E1:E24,3)"#.into())));
    set(&mut wb, "C459", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+3,AL1:AL24,E1:E24,3)"#.into())));
    set(&mut wb, "C460", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AL1:AL24,E1:E24,3)"#.into())));
    set(&mut wb, "C461", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AL1:AL24,E1:E24,3)"#.into())));
    set(&mut wb, "C462", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AL1:AL24,E1:E24,3)"#.into())));
    set(&mut wb, "C463", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AM1:AM24,E1:E24,1,3)"#.into())));
    set(&mut wb, "C464", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AM1:AM24,E1:E24,2,3)"#.into())));
    set(&mut wb, "C465", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AM1:AM24,E1:E24,3,3)"#.into())));
    set(&mut wb, "C466", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AM1:AM24,E1:E24,4,3)"#.into())));
    set(&mut wb, "C467", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AM1:AM24,E1:E24,5,3)"#.into())));
    set(&mut wb, "C468", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AM1:AM24,E1:E24,6,3)"#.into())));
    set(&mut wb, "C469", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AM1:AM24,E1:E24,7,3)"#.into())));
    set(&mut wb, "C470", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AM1:AM24,E1:E24,8,3)"#.into())));
    set(&mut wb, "C471", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AM1:AM24,E1:E24,3)"#.into())));
    set(&mut wb, "C472", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AM1:AM24,E1:E24,3)"#.into())));
    set(&mut wb, "C473", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+3,AM1:AM24,E1:E24,3)"#.into())));
    set(&mut wb, "C474", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AM1:AM24,E1:E24,3)"#.into())));
    set(&mut wb, "C475", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AM1:AM24,E1:E24,3)"#.into())));
    set(&mut wb, "C476", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(4,AM1:AM24,E1:E24,3)"#.into())));
    set(&mut wb, "C477", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AN1:AN24,E1:E24,1,4)"#.into())));
    set(&mut wb, "C478", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AN1:AN24,E1:E24,2,4)"#.into())));
    set(&mut wb, "C479", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AN1:AN24,E1:E24,3,4)"#.into())));
    set(&mut wb, "C480", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AN1:AN24,E1:E24,4,4)"#.into())));
    set(&mut wb, "C481", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AN1:AN24,E1:E24,5,4)"#.into())));
    set(&mut wb, "C482", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AN1:AN24,E1:E24,6,4)"#.into())));
    set(&mut wb, "C483", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AN1:AN24,E1:E24,7,4)"#.into())));
    set(&mut wb, "C484", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AN1:AN24,E1:E24,8,4)"#.into())));
    set(&mut wb, "C485", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AN1:AN24,E1:E24,4)"#.into())));
    set(&mut wb, "C486", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AN1:AN24,E1:E24,4)"#.into())));
    set(&mut wb, "C487", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+4,AN1:AN24,E1:E24,4)"#.into())));
    set(&mut wb, "C488", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AN1:AN24,E1:E24,4)"#.into())));
    set(&mut wb, "C489", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AN1:AN24,E1:E24,4)"#.into())));
    set(&mut wb, "C490", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,AN1:AN24,E1:E24,4)"#.into())));
    set(&mut wb, "C491", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AO1:AO24,E1:E24,1,4)"#.into())));
    set(&mut wb, "C492", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AO1:AO24,E1:E24,2,4)"#.into())));
    set(&mut wb, "C493", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AO1:AO24,E1:E24,3,4)"#.into())));
    set(&mut wb, "C494", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AO1:AO24,E1:E24,4,4)"#.into())));
    set(&mut wb, "C495", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AO1:AO24,E1:E24,5,4)"#.into())));
    set(&mut wb, "C496", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AO1:AO24,E1:E24,6,4)"#.into())));
    set(&mut wb, "C497", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AO1:AO24,E1:E24,7,4)"#.into())));
    set(&mut wb, "C498", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AO1:AO24,E1:E24,8,4)"#.into())));
    set(&mut wb, "C499", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AO1:AO24,E1:E24,4)"#.into())));
    set(&mut wb, "C500", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AO1:AO24,E1:E24,4)"#.into())));
    set(&mut wb, "C501", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+4,AO1:AO24,E1:E24,4)"#.into())));
    set(&mut wb, "C502", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AO1:AO24,E1:E24,4)"#.into())));
    set(&mut wb, "C503", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AO1:AO24,E1:E24,4)"#.into())));
    set(&mut wb, "C504", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,AO1:AO24,E1:E24,4)"#.into())));
    set(&mut wb, "C505", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AP1:AP24,E1:E24,1,4)"#.into())));
    set(&mut wb, "C506", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AP1:AP24,E1:E24,2,4)"#.into())));
    set(&mut wb, "C507", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AP1:AP24,E1:E24,3,4)"#.into())));
    set(&mut wb, "C508", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AP1:AP24,E1:E24,4,4)"#.into())));
    set(&mut wb, "C509", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AP1:AP24,E1:E24,5,4)"#.into())));
    set(&mut wb, "C510", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AP1:AP24,E1:E24,6,4)"#.into())));
    set(&mut wb, "C511", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AP1:AP24,E1:E24,7,4)"#.into())));
    set(&mut wb, "C512", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AP1:AP24,E1:E24,8,4)"#.into())));
    set(&mut wb, "C513", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AP1:AP24,E1:E24,4)"#.into())));
    set(&mut wb, "C514", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AP1:AP24,E1:E24,4)"#.into())));
    set(&mut wb, "C515", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+4,AP1:AP24,E1:E24,4)"#.into())));
    set(&mut wb, "C516", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AP1:AP24,E1:E24,4)"#.into())));
    set(&mut wb, "C517", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AP1:AP24,E1:E24,4)"#.into())));
    set(&mut wb, "C518", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,AP1:AP24,E1:E24,4)"#.into())));
    set(&mut wb, "C519", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,1,6)"#.into())));
    set(&mut wb, "C520", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,2,6)"#.into())));
    set(&mut wb, "C521", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,3,6)"#.into())));
    set(&mut wb, "C522", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,4,6)"#.into())));
    set(&mut wb, "C523", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,5,6)"#.into())));
    set(&mut wb, "C524", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,6,6)"#.into())));
    set(&mut wb, "C525", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,7,6)"#.into())));
    set(&mut wb, "C526", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,8,6)"#.into())));
    set(&mut wb, "C527", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AQ1:AQ24,E1:E24,6)"#.into())));
    set(&mut wb, "C528", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AQ1:AQ24,E1:E24,6)"#.into())));
    set(&mut wb, "C529", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+6,AQ1:AQ24,E1:E24,6)"#.into())));
    set(&mut wb, "C530", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AQ1:AQ24,E1:E24,6)"#.into())));
    set(&mut wb, "C531", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AQ1:AQ24,E1:E24,6)"#.into())));
    set(&mut wb, "C532", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(7,AQ1:AQ24,E1:E24,6)"#.into())));
    set(&mut wb, "C533", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AR1:AR24,E1:E24,1,6)"#.into())));
    set(&mut wb, "C534", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AR1:AR24,E1:E24,2,6)"#.into())));
    set(&mut wb, "C535", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AR1:AR24,E1:E24,3,6)"#.into())));
    set(&mut wb, "C536", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AR1:AR24,E1:E24,4,6)"#.into())));
    set(&mut wb, "C537", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AR1:AR24,E1:E24,5,6)"#.into())));
    set(&mut wb, "C538", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AR1:AR24,E1:E24,6,6)"#.into())));
    set(&mut wb, "C539", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AR1:AR24,E1:E24,7,6)"#.into())));
    set(&mut wb, "C540", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AR1:AR24,E1:E24,8,6)"#.into())));
    set(&mut wb, "C541", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AR1:AR24,E1:E24,6)"#.into())));
    set(&mut wb, "C542", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AR1:AR24,E1:E24,6)"#.into())));
    set(&mut wb, "C543", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+6,AR1:AR24,E1:E24,6)"#.into())));
    set(&mut wb, "C544", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AR1:AR24,E1:E24,6)"#.into())));
    set(&mut wb, "C545", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AR1:AR24,E1:E24,6)"#.into())));
    set(&mut wb, "C546", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(7,AR1:AR24,E1:E24,6)"#.into())));
    set(&mut wb, "C547", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AS1:AS24,E1:E24,1,6)"#.into())));
    set(&mut wb, "C548", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AS1:AS24,E1:E24,2,6)"#.into())));
    set(&mut wb, "C549", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AS1:AS24,E1:E24,3,6)"#.into())));
    set(&mut wb, "C550", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AS1:AS24,E1:E24,4,6)"#.into())));
    set(&mut wb, "C551", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AS1:AS24,E1:E24,5,6)"#.into())));
    set(&mut wb, "C552", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AS1:AS24,E1:E24,6,6)"#.into())));
    set(&mut wb, "C553", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AS1:AS24,E1:E24,7,6)"#.into())));
    set(&mut wb, "C554", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AS1:AS24,E1:E24,8,6)"#.into())));
    set(&mut wb, "C555", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AS1:AS24,E1:E24,6)"#.into())));
    set(&mut wb, "C556", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AS1:AS24,E1:E24,6)"#.into())));
    set(&mut wb, "C557", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+6,AS1:AS24,E1:E24,6)"#.into())));
    set(&mut wb, "C558", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AS1:AS24,E1:E24,6)"#.into())));
    set(&mut wb, "C559", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AS1:AS24,E1:E24,6)"#.into())));
    set(&mut wb, "C560", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(7,AS1:AS24,E1:E24,6)"#.into())));
    set(&mut wb, "C561", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AT1:AT24,E1:E24,1,7)"#.into())));
    set(&mut wb, "C562", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AT1:AT24,E1:E24,2,7)"#.into())));
    set(&mut wb, "C563", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AT1:AT24,E1:E24,3,7)"#.into())));
    set(&mut wb, "C564", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AT1:AT24,E1:E24,4,7)"#.into())));
    set(&mut wb, "C565", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AT1:AT24,E1:E24,5,7)"#.into())));
    set(&mut wb, "C566", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AT1:AT24,E1:E24,6,7)"#.into())));
    set(&mut wb, "C567", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AT1:AT24,E1:E24,7,7)"#.into())));
    set(&mut wb, "C568", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AT1:AT24,E1:E24,8,7)"#.into())));
    set(&mut wb, "C569", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AT1:AT24,E1:E24,7)"#.into())));
    set(&mut wb, "C570", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AT1:AT24,E1:E24,7)"#.into())));
    set(&mut wb, "C571", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+7,AT1:AT24,E1:E24,7)"#.into())));
    set(&mut wb, "C572", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AT1:AT24,E1:E24,7)"#.into())));
    set(&mut wb, "C573", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AT1:AT24,E1:E24,7)"#.into())));
    set(&mut wb, "C574", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(8,AT1:AT24,E1:E24,7)"#.into())));
    set(&mut wb, "C575", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AU1:AU24,E1:E24,1,7)"#.into())));
    set(&mut wb, "C576", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AU1:AU24,E1:E24,2,7)"#.into())));
    set(&mut wb, "C577", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AU1:AU24,E1:E24,3,7)"#.into())));
    set(&mut wb, "C578", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AU1:AU24,E1:E24,4,7)"#.into())));
    set(&mut wb, "C579", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AU1:AU24,E1:E24,5,7)"#.into())));
    set(&mut wb, "C580", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AU1:AU24,E1:E24,6,7)"#.into())));
    set(&mut wb, "C581", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AU1:AU24,E1:E24,7,7)"#.into())));
    set(&mut wb, "C582", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AU1:AU24,E1:E24,8,7)"#.into())));
    set(&mut wb, "C583", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AU1:AU24,E1:E24,7)"#.into())));
    set(&mut wb, "C584", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AU1:AU24,E1:E24,7)"#.into())));
    set(&mut wb, "C585", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+7,AU1:AU24,E1:E24,7)"#.into())));
    set(&mut wb, "C586", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AU1:AU24,E1:E24,7)"#.into())));
    set(&mut wb, "C587", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AU1:AU24,E1:E24,7)"#.into())));
    set(&mut wb, "C588", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(8,AU1:AU24,E1:E24,7)"#.into())));
    set(&mut wb, "C589", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AV1:AV24,E1:E24,1,7)"#.into())));
    set(&mut wb, "C590", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AV1:AV24,E1:E24,2,7)"#.into())));
    set(&mut wb, "C591", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AV1:AV24,E1:E24,3,7)"#.into())));
    set(&mut wb, "C592", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AV1:AV24,E1:E24,4,7)"#.into())));
    set(&mut wb, "C593", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AV1:AV24,E1:E24,5,7)"#.into())));
    set(&mut wb, "C594", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AV1:AV24,E1:E24,6,7)"#.into())));
    set(&mut wb, "C595", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AV1:AV24,E1:E24,7,7)"#.into())));
    set(&mut wb, "C596", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AV1:AV24,E1:E24,8,7)"#.into())));
    set(&mut wb, "C597", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,AV1:AV24,E1:E24,7)"#.into())));
    set(&mut wb, "C598", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,AV1:AV24,E1:E24,7)"#.into())));
    set(&mut wb, "C599", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+7,AV1:AV24,E1:E24,7)"#.into())));
    set(&mut wb, "C600", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AV1:AV24,E1:E24,7)"#.into())));
    set(&mut wb, "C601", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AV1:AV24,E1:E24,7)"#.into())));
    set(&mut wb, "C602", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(8,AV1:AV24,E1:E24,7)"#.into())));
    set(&mut wb, "C603", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AW1:AW36,E1:E36,1,12)"#.into())));
    set(&mut wb, "C604", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AW1:AW36,E1:E36,2,12)"#.into())));
    set(&mut wb, "C605", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AW1:AW36,E1:E36,3,12)"#.into())));
    set(&mut wb, "C606", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AW1:AW36,E1:E36,4,12)"#.into())));
    set(&mut wb, "C607", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AW1:AW36,E1:E36,5,12)"#.into())));
    set(&mut wb, "C608", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AW1:AW36,E1:E36,6,12)"#.into())));
    set(&mut wb, "C609", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AW1:AW36,E1:E36,7,12)"#.into())));
    set(&mut wb, "C610", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AW1:AW36,E1:E36,8,12)"#.into())));
    set(&mut wb, "C611", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+1,AW1:AW36,E1:E36,12)"#.into())));
    set(&mut wb, "C612", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+2,AW1:AW36,E1:E36,12)"#.into())));
    set(&mut wb, "C613", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+12,AW1:AW36,E1:E36,12)"#.into())));
    set(&mut wb, "C614", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AW1:AW36,E1:E36,12)"#.into())));
    set(&mut wb, "C615", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AW1:AW36,E1:E36,12)"#.into())));
    set(&mut wb, "C616", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(13,AW1:AW36,E1:E36,12)"#.into())));
    set(&mut wb, "C617", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AX1:AX36,E1:E36,1,12)"#.into())));
    set(&mut wb, "C618", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AX1:AX36,E1:E36,2,12)"#.into())));
    set(&mut wb, "C619", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AX1:AX36,E1:E36,3,12)"#.into())));
    set(&mut wb, "C620", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AX1:AX36,E1:E36,4,12)"#.into())));
    set(&mut wb, "C621", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AX1:AX36,E1:E36,5,12)"#.into())));
    set(&mut wb, "C622", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AX1:AX36,E1:E36,6,12)"#.into())));
    set(&mut wb, "C623", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AX1:AX36,E1:E36,7,12)"#.into())));
    set(&mut wb, "C624", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AX1:AX36,E1:E36,8,12)"#.into())));
    set(&mut wb, "C625", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+1,AX1:AX36,E1:E36,12)"#.into())));
    set(&mut wb, "C626", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+2,AX1:AX36,E1:E36,12)"#.into())));
    set(&mut wb, "C627", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+12,AX1:AX36,E1:E36,12)"#.into())));
    set(&mut wb, "C628", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AX1:AX36,E1:E36,12)"#.into())));
    set(&mut wb, "C629", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AX1:AX36,E1:E36,12)"#.into())));
    set(&mut wb, "C630", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(13,AX1:AX36,E1:E36,12)"#.into())));
    set(&mut wb, "C631", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AY1:AY36,E1:E36,1,12)"#.into())));
    set(&mut wb, "C632", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AY1:AY36,E1:E36,2,12)"#.into())));
    set(&mut wb, "C633", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AY1:AY36,E1:E36,3,12)"#.into())));
    set(&mut wb, "C634", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AY1:AY36,E1:E36,4,12)"#.into())));
    set(&mut wb, "C635", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AY1:AY36,E1:E36,5,12)"#.into())));
    set(&mut wb, "C636", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AY1:AY36,E1:E36,6,12)"#.into())));
    set(&mut wb, "C637", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AY1:AY36,E1:E36,7,12)"#.into())));
    set(&mut wb, "C638", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AY1:AY36,E1:E36,8,12)"#.into())));
    set(&mut wb, "C639", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+1,AY1:AY36,E1:E36,12)"#.into())));
    set(&mut wb, "C640", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+2,AY1:AY36,E1:E36,12)"#.into())));
    set(&mut wb, "C641", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(36+12,AY1:AY36,E1:E36,12)"#.into())));
    set(&mut wb, "C642", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AY1:AY36,E1:E36,12)"#.into())));
    set(&mut wb, "C643", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AY1:AY36,E1:E36,12)"#.into())));
    set(&mut wb, "C644", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(13,AY1:AY36,E1:E36,12)"#.into())));
    set(&mut wb, "C645", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,1,4)"#.into())));
    set(&mut wb, "C646", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,2,4)"#.into())));
    set(&mut wb, "C647", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,3,4)"#.into())));
    set(&mut wb, "C648", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,4,4)"#.into())));
    set(&mut wb, "C649", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,5,4)"#.into())));
    set(&mut wb, "C650", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,6,4)"#.into())));
    set(&mut wb, "C651", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,7,4)"#.into())));
    set(&mut wb, "C652", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,8,4)"#.into())));
    set(&mut wb, "C653", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(8+1,AZ1:AZ8,E1:E8,4)"#.into())));
    set(&mut wb, "C654", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(8+2,AZ1:AZ8,E1:E8,4)"#.into())));
    set(&mut wb, "C655", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(8+4,AZ1:AZ8,E1:E8,4)"#.into())));
    set(&mut wb, "C656", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,AZ1:AZ8,E1:E8,4)"#.into())));
    set(&mut wb, "C657", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,AZ1:AZ8,E1:E8,4)"#.into())));
    set(&mut wb, "C658", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,AZ1:AZ8,E1:E8,4)"#.into())));
    set(&mut wb, "C659", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BA1:BA9,E1:E9,1,4)"#.into())));
    set(&mut wb, "C660", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BA1:BA9,E1:E9,2,4)"#.into())));
    set(&mut wb, "C661", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BA1:BA9,E1:E9,3,4)"#.into())));
    set(&mut wb, "C662", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BA1:BA9,E1:E9,4,4)"#.into())));
    set(&mut wb, "C663", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BA1:BA9,E1:E9,5,4)"#.into())));
    set(&mut wb, "C664", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BA1:BA9,E1:E9,6,4)"#.into())));
    set(&mut wb, "C665", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BA1:BA9,E1:E9,7,4)"#.into())));
    set(&mut wb, "C666", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BA1:BA9,E1:E9,8,4)"#.into())));
    set(&mut wb, "C667", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(9+1,BA1:BA9,E1:E9,4)"#.into())));
    set(&mut wb, "C668", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(9+2,BA1:BA9,E1:E9,4)"#.into())));
    set(&mut wb, "C669", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(9+4,BA1:BA9,E1:E9,4)"#.into())));
    set(&mut wb, "C670", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,BA1:BA9,E1:E9,4)"#.into())));
    set(&mut wb, "C671", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,BA1:BA9,E1:E9,4)"#.into())));
    set(&mut wb, "C672", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,BA1:BA9,E1:E9,4)"#.into())));
    set(&mut wb, "C673", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BB1:BB12,E1:E12,1,4)"#.into())));
    set(&mut wb, "C674", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BB1:BB12,E1:E12,2,4)"#.into())));
    set(&mut wb, "C675", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BB1:BB12,E1:E12,3,4)"#.into())));
    set(&mut wb, "C676", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BB1:BB12,E1:E12,4,4)"#.into())));
    set(&mut wb, "C677", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BB1:BB12,E1:E12,5,4)"#.into())));
    set(&mut wb, "C678", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BB1:BB12,E1:E12,6,4)"#.into())));
    set(&mut wb, "C679", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BB1:BB12,E1:E12,7,4)"#.into())));
    set(&mut wb, "C680", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BB1:BB12,E1:E12,8,4)"#.into())));
    set(&mut wb, "C681", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+1,BB1:BB12,E1:E12,4)"#.into())));
    set(&mut wb, "C682", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+2,BB1:BB12,E1:E12,4)"#.into())));
    set(&mut wb, "C683", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(12+4,BB1:BB12,E1:E12,4)"#.into())));
    set(&mut wb, "C684", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,BB1:BB12,E1:E12,4)"#.into())));
    set(&mut wb, "C685", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,BB1:BB12,E1:E12,4)"#.into())));
    set(&mut wb, "C686", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,BB1:BB12,E1:E12,4)"#.into())));
    set(&mut wb, "C687", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BC1:BC13,E1:E13,1,4)"#.into())));
    set(&mut wb, "C688", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BC1:BC13,E1:E13,2,4)"#.into())));
    set(&mut wb, "C689", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BC1:BC13,E1:E13,3,4)"#.into())));
    set(&mut wb, "C690", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BC1:BC13,E1:E13,4,4)"#.into())));
    set(&mut wb, "C691", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BC1:BC13,E1:E13,5,4)"#.into())));
    set(&mut wb, "C692", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BC1:BC13,E1:E13,6,4)"#.into())));
    set(&mut wb, "C693", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BC1:BC13,E1:E13,7,4)"#.into())));
    set(&mut wb, "C694", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BC1:BC13,E1:E13,8,4)"#.into())));
    set(&mut wb, "C695", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(13+1,BC1:BC13,E1:E13,4)"#.into())));
    set(&mut wb, "C696", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(13+2,BC1:BC13,E1:E13,4)"#.into())));
    set(&mut wb, "C697", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(13+4,BC1:BC13,E1:E13,4)"#.into())));
    set(&mut wb, "C698", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,BC1:BC13,E1:E13,4)"#.into())));
    set(&mut wb, "C699", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,BC1:BC13,E1:E13,4)"#.into())));
    set(&mut wb, "C700", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,BC1:BC13,E1:E13,4)"#.into())));
    set(&mut wb, "C701", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BD1:BD16,E1:E16,1,4)"#.into())));
    set(&mut wb, "C702", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BD1:BD16,E1:E16,2,4)"#.into())));
    set(&mut wb, "C703", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BD1:BD16,E1:E16,3,4)"#.into())));
    set(&mut wb, "C704", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BD1:BD16,E1:E16,4,4)"#.into())));
    set(&mut wb, "C705", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BD1:BD16,E1:E16,5,4)"#.into())));
    set(&mut wb, "C706", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BD1:BD16,E1:E16,6,4)"#.into())));
    set(&mut wb, "C707", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BD1:BD16,E1:E16,7,4)"#.into())));
    set(&mut wb, "C708", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BD1:BD16,E1:E16,8,4)"#.into())));
    set(&mut wb, "C709", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+1,BD1:BD16,E1:E16,4)"#.into())));
    set(&mut wb, "C710", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+2,BD1:BD16,E1:E16,4)"#.into())));
    set(&mut wb, "C711", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(16+4,BD1:BD16,E1:E16,4)"#.into())));
    set(&mut wb, "C712", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,BD1:BD16,E1:E16,4)"#.into())));
    set(&mut wb, "C713", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,BD1:BD16,E1:E16,4)"#.into())));
    set(&mut wb, "C714", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,BD1:BD16,E1:E16,4)"#.into())));
    set(&mut wb, "C715", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BE1:BE20,E1:E20,1,4)"#.into())));
    set(&mut wb, "C716", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BE1:BE20,E1:E20,2,4)"#.into())));
    set(&mut wb, "C717", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BE1:BE20,E1:E20,3,4)"#.into())));
    set(&mut wb, "C718", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BE1:BE20,E1:E20,4,4)"#.into())));
    set(&mut wb, "C719", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BE1:BE20,E1:E20,5,4)"#.into())));
    set(&mut wb, "C720", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BE1:BE20,E1:E20,6,4)"#.into())));
    set(&mut wb, "C721", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BE1:BE20,E1:E20,7,4)"#.into())));
    set(&mut wb, "C722", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BE1:BE20,E1:E20,8,4)"#.into())));
    set(&mut wb, "C723", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(20+1,BE1:BE20,E1:E20,4)"#.into())));
    set(&mut wb, "C724", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(20+2,BE1:BE20,E1:E20,4)"#.into())));
    set(&mut wb, "C725", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(20+4,BE1:BE20,E1:E20,4)"#.into())));
    set(&mut wb, "C726", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,BE1:BE20,E1:E20,4)"#.into())));
    set(&mut wb, "C727", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,BE1:BE20,E1:E20,4)"#.into())));
    set(&mut wb, "C728", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,BE1:BE20,E1:E20,4)"#.into())));
    set(&mut wb, "C729", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BF1:BF24,E1:E24,1,4)"#.into())));
    set(&mut wb, "C730", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BF1:BF24,E1:E24,2,4)"#.into())));
    set(&mut wb, "C731", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BF1:BF24,E1:E24,3,4)"#.into())));
    set(&mut wb, "C732", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BF1:BF24,E1:E24,4,4)"#.into())));
    set(&mut wb, "C733", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BF1:BF24,E1:E24,5,4)"#.into())));
    set(&mut wb, "C734", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BF1:BF24,E1:E24,6,4)"#.into())));
    set(&mut wb, "C735", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BF1:BF24,E1:E24,7,4)"#.into())));
    set(&mut wb, "C736", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BF1:BF24,E1:E24,8,4)"#.into())));
    set(&mut wb, "C737", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+1,BF1:BF24,E1:E24,4)"#.into())));
    set(&mut wb, "C738", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+2,BF1:BF24,E1:E24,4)"#.into())));
    set(&mut wb, "C739", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(24+4,BF1:BF24,E1:E24,4)"#.into())));
    set(&mut wb, "C740", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,BF1:BF24,E1:E24,4)"#.into())));
    set(&mut wb, "C741", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,BF1:BF24,E1:E24,4)"#.into())));
    set(&mut wb, "C742", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,BF1:BF24,E1:E24,4)"#.into())));
    set(&mut wb, "C743", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BG1:BG32,E1:E32,1,4)"#.into())));
    set(&mut wb, "C744", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BG1:BG32,E1:E32,2,4)"#.into())));
    set(&mut wb, "C745", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BG1:BG32,E1:E32,3,4)"#.into())));
    set(&mut wb, "C746", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BG1:BG32,E1:E32,4,4)"#.into())));
    set(&mut wb, "C747", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BG1:BG32,E1:E32,5,4)"#.into())));
    set(&mut wb, "C748", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BG1:BG32,E1:E32,6,4)"#.into())));
    set(&mut wb, "C749", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BG1:BG32,E1:E32,7,4)"#.into())));
    set(&mut wb, "C750", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS.STAT(BG1:BG32,E1:E32,8,4)"#.into())));
    set(&mut wb, "C751", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(32+1,BG1:BG32,E1:E32,4)"#.into())));
    set(&mut wb, "C752", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(32+2,BG1:BG32,E1:E32,4)"#.into())));
    set(&mut wb, "C753", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(32+4,BG1:BG32,E1:E32,4)"#.into())));
    set(&mut wb, "C754", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(1,BG1:BG32,E1:E32,4)"#.into())));
    set(&mut wb, "C755", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(2,BG1:BG32,E1:E32,4)"#.into())));
    set(&mut wb, "C756", Cell::value(Value::Text(r#"_xlfn.FORECAST.ETS(5,BG1:BG32,E1:E32,4)"#.into())));
    wb
}

#[test]
#[ignore = "held as P02-327: needs Excel's seasonal parameter search; rows with Excel's own parameters pinned are covered in crates/functions ets unit tests"]
fn ets_init_states_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B1", r#"=FORECAST.ETS.STAT(F1:F16,E1:E16,1,4)"#, Want::Num(0.9)),
        ("B2", r#"=FORECAST.ETS.STAT(F1:F16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B3", r#"=FORECAST.ETS.STAT(F1:F16,E1:E16,3,4)"#, Want::Num(0.099)),
        ("B4", r#"=FORECAST.ETS.STAT(F1:F16,E1:E16,4,4)"#, Want::Num(0.05034164819700195)),
        ("B5", r#"=FORECAST.ETS.STAT(F1:F16,E1:E16,5,4)"#, Want::Num(0.004213266705531547)),
        ("B6", r#"=FORECAST.ETS.STAT(F1:F16,E1:E16,6,4)"#, Want::Num(0.5201970313690202)),
        ("B7", r#"=FORECAST.ETS.STAT(F1:F16,E1:E16,7,4)"#, Want::Num(0.7154976161135799)),
        ("B8", r#"=FORECAST.ETS.STAT(F1:F16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B9", r#"=FORECAST.ETS(16+1,F1:F16,E1:E16,4)"#, Want::Num(143.84321179899604)),
        ("B10", r#"=FORECAST.ETS(16+2,F1:F16,E1:E16,4)"#, Want::Num(135.50248977296118)),
        ("B11", r#"=FORECAST.ETS(16+4,F1:F16,E1:E16,4)"#, Want::Num(128.0741556344724)),
        ("B12", r#"=FORECAST.ETS(1,F1:F16,E1:E16,4)"#, Want::Num(115.54707622236046)),
        ("B13", r#"=FORECAST.ETS(2,F1:F16,E1:E16,4)"#, Want::Num(107.20635419632559)),
        ("B14", r#"=FORECAST.ETS(5,F1:F16,E1:E16,4)"#, Want::Num(122.62111011651936)),
        ("B15", r#"=FORECAST.ETS.STAT(G1:G16,E1:E16,1,4)"#, Want::Num(0.002)),
        ("B16", r#"=FORECAST.ETS.STAT(G1:G16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B17", r#"=FORECAST.ETS.STAT(G1:G16,E1:E16,3,4)"#, Want::Num(0.125)),
        ("B18", r#"=FORECAST.ETS.STAT(G1:G16,E1:E16,4,4)"#, Want::Num(0.19215694597466212)),
        ("B19", r#"=FORECAST.ETS.STAT(G1:G16,E1:E16,5,4)"#, Want::Num(0.01563201779908049)),
        ("B20", r#"=FORECAST.ETS.STAT(G1:G16,E1:E16,6,4)"#, Want::Num(1.900218687971659)),
        ("B21", r#"=FORECAST.ETS.STAT(G1:G16,E1:E16,7,4)"#, Want::Num(1.9179647568113833)),
        ("B22", r#"=FORECAST.ETS.STAT(G1:G16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B23", r#"=FORECAST.ETS(16+1,G1:G16,E1:E16,4)"#, Want::Num(141.96258095746387)),
        ("B24", r#"=FORECAST.ETS(16+2,G1:G16,E1:E16,4)"#, Want::Num(138.27730699229355)),
        ("B25", r#"=FORECAST.ETS(16+4,G1:G16,E1:E16,4)"#, Want::Num(126.70254643895115)),
        ("B26", r#"=FORECAST.ETS(1,G1:G16,E1:E16,4)"#, Want::Num(112.37438014874166)),
        ("B27", r#"=FORECAST.ETS(2,G1:G16,E1:E16,4)"#, Want::Num(108.68910618357137)),
        ("B28", r#"=FORECAST.ETS(5,G1:G16,E1:E16,4)"#, Want::Num(119.77143035092222)),
        ("B29", r#"=FORECAST.ETS.STAT(H1:H16,E1:E16,1,4)"#, Want::Num(0.126)),
        ("B30", r#"=FORECAST.ETS.STAT(H1:H16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B31", r#"=FORECAST.ETS.STAT(H1:H16,E1:E16,3,4)"#, Want::Num(0.001)),
        ("B32", r#"=FORECAST.ETS.STAT(H1:H16,E1:E16,4,4)"#, Want::Num(0.2458686143544095)),
        ("B33", r#"=FORECAST.ETS.STAT(H1:H16,E1:E16,5,4)"#, Want::Num(0.020142387905088915)),
        ("B34", r#"=FORECAST.ETS.STAT(H1:H16,E1:E16,6,4)"#, Want::Num(2.4313674086158272)),
        ("B35", r#"=FORECAST.ETS.STAT(H1:H16,E1:E16,7,4)"#, Want::Num(2.528460993854363)),
        ("B36", r#"=FORECAST.ETS.STAT(H1:H16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B37", r#"=FORECAST.ETS(16+1,H1:H16,E1:E16,4)"#, Want::Num(142.2719912400827)),
        ("B38", r#"=FORECAST.ETS(16+2,H1:H16,E1:E16,4)"#, Want::Num(134.4782260122077)),
        ("B39", r#"=FORECAST.ETS(16+4,H1:H16,E1:E16,4)"#, Want::Num(126.13620994071246)),
        ("B40", r#"=FORECAST.ETS(1,H1:H16,E1:E16,4)"#, Want::Num(113.01926585225843)),
        ("B41", r#"=FORECAST.ETS(2,H1:H16,E1:E16,4)"#, Want::Num(105.22550062438341)),
        ("B42", r#"=FORECAST.ETS(5,H1:H16,E1:E16,4)"#, Want::Num(120.3324471992145)),
        ("B43", r#"=FORECAST.ETS.STAT(I1:I16,E1:E16,1,4)"#, Want::Num(0.126)),
        ("B44", r#"=FORECAST.ETS.STAT(I1:I16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B45", r#"=FORECAST.ETS.STAT(I1:I16,E1:E16,3,4)"#, Want::Num(0.001)),
        ("B46", r#"=FORECAST.ETS.STAT(I1:I16,E1:E16,4,4)"#, Want::Num(0.26423500357827856)),
        ("B47", r#"=FORECAST.ETS.STAT(I1:I16,E1:E16,5,4)"#, Want::Num(0.01954143065132907)),
        ("B48", r#"=FORECAST.ETS.STAT(I1:I16,E1:E16,6,4)"#, Want::Num(2.3781150322045073)),
        ("B49", r#"=FORECAST.ETS.STAT(I1:I16,E1:E16,7,4)"#, Want::Num(2.4711988129187454)),
        ("B50", r#"=FORECAST.ETS.STAT(I1:I16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B51", r#"=FORECAST.ETS(16+1,I1:I16,E1:E16,4)"#, Want::Num(141.4104786993988)),
        ("B52", r#"=FORECAST.ETS(16+2,I1:I16,E1:E16,4)"#, Want::Num(134.19709357104685)),
        ("B53", r#"=FORECAST.ETS(16+4,I1:I16,E1:E16,4)"#, Want::Num(130.7601646594412)),
        ("B54", r#"=FORECAST.ETS(1,I1:I16,E1:E16,4)"#, Want::Num(112.83113870697925)),
        ("B55", r#"=FORECAST.ETS(2,I1:I16,E1:E16,4)"#, Want::Num(105.61775357862727)),
        ("B56", r#"=FORECAST.ETS(5,I1:I16,E1:E16,4)"#, Want::Num(119.97597370508414)),
        ("B57", r#"=FORECAST.ETS.STAT(J1:J16,E1:E16,1,4)"#, Want::Num(0.501)),
        ("B58", r#"=FORECAST.ETS.STAT(J1:J16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B59", r#"=FORECAST.ETS.STAT(J1:J16,E1:E16,3,4)"#, Want::Num(0.001)),
        ("B60", r#"=FORECAST.ETS.STAT(J1:J16,E1:E16,4,4)"#, Want::Num(0.15823136134074092)),
        ("B61", r#"=FORECAST.ETS.STAT(J1:J16,E1:E16,5,4)"#, Want::Num(0.014035467106475309)),
        ("B62", r#"=FORECAST.ETS.STAT(J1:J16,E1:E16,6,4)"#, Want::Num(1.8108700242329239)),
        ("B63", r#"=FORECAST.ETS.STAT(J1:J16,E1:E16,7,4)"#, Want::Num(2.4348076831838577)),
        ("B64", r#"=FORECAST.ETS.STAT(J1:J16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B65", r#"=FORECAST.ETS(16+1,J1:J16,E1:E16,4)"#, Want::Num(148.7287552819869)),
        ("B66", r#"=FORECAST.ETS(16+2,J1:J16,E1:E16,4)"#, Want::Num(136.10995133977093)),
        ("B67", r#"=FORECAST.ETS(16+4,J1:J16,E1:E16,4)"#, Want::Num(128.70881314150967)),
        ("B68", r#"=FORECAST.ETS(1,J1:J16,E1:E16,4)"#, Want::Num(116.86670359751244)),
        ("B69", r#"=FORECAST.ETS(2,J1:J16,E1:E16,4)"#, Want::Num(104.24789965529648)),
        ("B70", r#"=FORECAST.ETS(5,J1:J16,E1:E16,4)"#, Want::Num(124.83221651863106)),
        ("B71", r#"=FORECAST.ETS.STAT(K1:K16,E1:E16,1,4)"#, Want::Num(0.002)),
        ("B72", r#"=FORECAST.ETS.STAT(K1:K16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B73", r#"=FORECAST.ETS.STAT(K1:K16,E1:E16,3,4)"#, Want::Num(0.125)),
        ("B74", r#"=FORECAST.ETS.STAT(K1:K16,E1:E16,4,4)"#, Want::Num(0.1143821745344605)),
        ("B75", r#"=FORECAST.ETS.STAT(K1:K16,E1:E16,5,4)"#, Want::Num(0.009032635845104242)),
        ("B76", r#"=FORECAST.ETS.STAT(K1:K16,E1:E16,6,4)"#, Want::Num(1.1311126148407762)),
        ("B77", r#"=FORECAST.ETS.STAT(K1:K16,E1:E16,7,4)"#, Want::Num(1.5745482667846182)),
        ("B78", r#"=FORECAST.ETS.STAT(K1:K16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B79", r#"=FORECAST.ETS(16+1,K1:K16,E1:E16,4)"#, Want::Num(143.42051864103806)),
        ("B80", r#"=FORECAST.ETS(16+2,K1:K16,E1:E16,4)"#, Want::Num(139.91558626843732)),
        ("B81", r#"=FORECAST.ETS(16+4,K1:K16,E1:E16,4)"#, Want::Num(128.343012467834)),
        ("B82", r#"=FORECAST.ETS(1,K1:K16,E1:E16,4)"#, Want::Num(112.12607018178983)),
        ("B83", r#"=FORECAST.ETS(2,K1:K16,E1:E16,4)"#, Want::Num(108.6211378091891)),
        ("B84", r#"=FORECAST.ETS(5,K1:K16,E1:E16,4)"#, Want::Num(119.9496822966019)),
        ("B85", r#"=FORECAST.ETS.STAT(L1:L16,E1:E16,1,4)"#, Want::Num(0.126)),
        ("B86", r#"=FORECAST.ETS.STAT(L1:L16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B87", r#"=FORECAST.ETS.STAT(L1:L16,E1:E16,3,4)"#, Want::Num(0.001)),
        ("B88", r#"=FORECAST.ETS.STAT(L1:L16,E1:E16,4,4)"#, Want::Num(0.21282199997806114)),
        ("B89", r#"=FORECAST.ETS.STAT(L1:L16,E1:E16,5,4)"#, Want::Num(0.017498208317664098)),
        ("B90", r#"=FORECAST.ETS.STAT(L1:L16,E1:E16,6,4)"#, Want::Num(2.1045731108941603)),
        ("B91", r#"=FORECAST.ETS.STAT(L1:L16,E1:E16,7,4)"#, Want::Num(2.6326173837134648)),
        ("B92", r#"=FORECAST.ETS.STAT(L1:L16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B93", r#"=FORECAST.ETS(16+1,L1:L16,E1:E16,4)"#, Want::Num(143.22464506518952)),
        ("B94", r#"=FORECAST.ETS(16+2,L1:L16,E1:E16,4)"#, Want::Num(135.5413495385006)),
        ("B95", r#"=FORECAST.ETS(16+4,L1:L16,E1:E16,4)"#, Want::Num(127.4203801396944)),
        ("B96", r#"=FORECAST.ETS(1,L1:L16,E1:E16,4)"#, Want::Num(112.19975786645983)),
        ("B97", r#"=FORECAST.ETS(2,L1:L16,E1:E16,4)"#, Want::Num(104.51646233977094)),
        ("B98", r#"=FORECAST.ETS(5,L1:L16,E1:E16,4)"#, Want::Num(119.95597966614226)),
        ("B99", r#"=FORECAST.ETS.STAT(M1:M16,E1:E16,1,4)"#, Want::Num(0.126)),
        ("B100", r#"=FORECAST.ETS.STAT(M1:M16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B101", r#"=FORECAST.ETS.STAT(M1:M16,E1:E16,3,4)"#, Want::Num(0.001)),
        ("B102", r#"=FORECAST.ETS.STAT(M1:M16,E1:E16,4,4)"#, Want::Num(0.2255568861423377)),
        ("B103", r#"=FORECAST.ETS.STAT(M1:M16,E1:E16,5,4)"#, Want::Num(0.01677758513561406)),
        ("B104", r#"=FORECAST.ETS.STAT(M1:M16,E1:E16,6,4)"#, Want::Num(2.0300119752810395)),
        ("B105", r#"=FORECAST.ETS.STAT(M1:M16,E1:E16,7,4)"#, Want::Num(2.5915932828107433)),
        ("B106", r#"=FORECAST.ETS.STAT(M1:M16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B107", r#"=FORECAST.ETS(16+1,M1:M16,E1:E16,4)"#, Want::Num(142.38509232350725)),
        ("B108", r#"=FORECAST.ETS(16+2,M1:M16,E1:E16,4)"#, Want::Num(135.2823550036297)),
        ("B109", r#"=FORECAST.ETS(16+4,M1:M16,E1:E16,4)"#, Want::Num(132.0668436766939)),
        ("B110", r#"=FORECAST.ETS(1,M1:M16,E1:E16,4)"#, Want::Num(112.0306380057274)),
        ("B111", r#"=FORECAST.ETS(2,M1:M16,E1:E16,4)"#, Want::Num(104.92790068584985)),
        ("B112", r#"=FORECAST.ETS(5,M1:M16,E1:E16,4)"#, Want::Num(119.61925158517236)),
        ("B113", r#"=FORECAST.ETS.STAT(N1:N16,E1:E16,1,4)"#, Want::Num(0.251)),
        ("B114", r#"=FORECAST.ETS.STAT(N1:N16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B115", r#"=FORECAST.ETS.STAT(N1:N16,E1:E16,3,4)"#, Want::Num(0.001)),
        ("B116", r#"=FORECAST.ETS.STAT(N1:N16,E1:E16,4,4)"#, Want::Num(0.11061960575225004)),
        ("B117", r#"=FORECAST.ETS.STAT(N1:N16,E1:E16,5,4)"#, Want::Num(0.009566733622592808)),
        ("B118", r#"=FORECAST.ETS.STAT(N1:N16,E1:E16,6,4)"#, Want::Num(1.2659799324979726)),
        ("B119", r#"=FORECAST.ETS.STAT(N1:N16,E1:E16,7,4)"#, Want::Num(2.281796327419028)),
        ("B120", r#"=FORECAST.ETS.STAT(N1:N16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B121", r#"=FORECAST.ETS(16+1,N1:N16,E1:E16,4)"#, Want::Num(148.85701663289876)),
        ("B122", r#"=FORECAST.ETS(16+2,N1:N16,E1:E16,4)"#, Want::Num(137.6081961382184)),
        ("B123", r#"=FORECAST.ETS(16+4,N1:N16,E1:E16,4)"#, Want::Num(129.21901110129156)),
        ("B124", r#"=FORECAST.ETS(1,N1:N16,E1:E16,4)"#, Want::Num(114.96143451307181)),
        ("B125", r#"=FORECAST.ETS(2,N1:N16,E1:E16,4)"#, Want::Num(103.71261401839145)),
        ("B126", r#"=FORECAST.ETS(5,N1:N16,E1:E16,4)"#, Want::Num(123.43533004302854)),
        ("B127", r#"=FORECAST.ETS.STAT(O1:O16,E1:E16,1,4)"#, Want::Num(0.002)),
        ("B128", r#"=FORECAST.ETS.STAT(O1:O16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B129", r#"=FORECAST.ETS.STAT(O1:O16,E1:E16,3,4)"#, Want::Num(0.125)),
        ("B130", r#"=FORECAST.ETS.STAT(O1:O16,E1:E16,4,4)"#, Want::Num(0.10383768444948645)),
        ("B131", r#"=FORECAST.ETS.STAT(O1:O16,E1:E16,5,4)"#, Want::Num(0.007343543106838007)),
        ("B132", r#"=FORECAST.ETS.STAT(O1:O16,E1:E16,6,4)"#, Want::Num(0.9114641190566033)),
        ("B133", r#"=FORECAST.ETS.STAT(O1:O16,E1:E16,7,4)"#, Want::Num(1.0898198755203181)),
        ("B134", r#"=FORECAST.ETS.STAT(O1:O16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B135", r#"=FORECAST.ETS(16+1,O1:O16,E1:E16,4)"#, Want::Num(144.58764457124644)),
        ("B136", r#"=FORECAST.ETS(16+2,O1:O16,E1:E16,4)"#, Want::Num(139.07387316537663)),
        ("B137", r#"=FORECAST.ETS(16+4,O1:O16,E1:E16,4)"#, Want::Num(129.6641840142933)),
        ("B138", r#"=FORECAST.ETS(1,O1:O16,E1:E16,4)"#, Want::Num(111.883242930462)),
        ("B139", r#"=FORECAST.ETS(2,O1:O16,E1:E16,4)"#, Want::Num(106.36947152459219)),
        ("B140", r#"=FORECAST.ETS(5,O1:O16,E1:E16,4)"#, Want::Num(120.05934334065812)),
        ("B141", r#"=FORECAST.ETS.STAT(P1:P16,E1:E16,1,4)"#, Want::Num(0.002)),
        ("B142", r#"=FORECAST.ETS.STAT(P1:P16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B143", r#"=FORECAST.ETS.STAT(P1:P16,E1:E16,3,4)"#, Want::Num(0.125)),
        ("B144", r#"=FORECAST.ETS.STAT(P1:P16,E1:E16,4,4)"#, Want::Num(0.2778935597424568)),
        ("B145", r#"=FORECAST.ETS.STAT(P1:P16,E1:E16,5,4)"#, Want::Num(0.021166937738835292)),
        ("B146", r#"=FORECAST.ETS.STAT(P1:P16,E1:E16,6,4)"#, Want::Num(2.5627961620693234)),
        ("B147", r#"=FORECAST.ETS.STAT(P1:P16,E1:E16,7,4)"#, Want::Num(3.891412144826136)),
        ("B148", r#"=FORECAST.ETS.STAT(P1:P16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B149", r#"=FORECAST.ETS(16+1,P1:P16,E1:E16,4)"#, Want::Num(144.79285293006012)),
        ("B150", r#"=FORECAST.ETS(16+2,P1:P16,E1:E16,4)"#, Want::Num(138.19298203055487)),
        ("B151", r#"=FORECAST.ETS(16+4,P1:P16,E1:E16,4)"#, Want::Num(130.2598181975542)),
        ("B152", r#"=FORECAST.ETS(1,P1:P16,E1:E16,4)"#, Want::Num(111.85573856469114)),
        ("B153", r#"=FORECAST.ETS(2,P1:P16,E1:E16,4)"#, Want::Num(105.2558676651859)),
        ("B154", r#"=FORECAST.ETS(5,P1:P16,E1:E16,4)"#, Want::Num(120.09001715603338)),
        ("B155", r#"=FORECAST.ETS.STAT(Q1:Q16,E1:E16,1,4)"#, Want::Num(0.002)),
        ("B156", r#"=FORECAST.ETS.STAT(Q1:Q16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B157", r#"=FORECAST.ETS.STAT(Q1:Q16,E1:E16,3,4)"#, Want::Num(0.125)),
        ("B158", r#"=FORECAST.ETS.STAT(Q1:Q16,E1:E16,4,4)"#, Want::Num(0.2875465503916597)),
        ("B159", r#"=FORECAST.ETS.STAT(Q1:Q16,E1:E16,5,4)"#, Want::Num(0.021918426627270948)),
        ("B160", r#"=FORECAST.ETS.STAT(Q1:Q16,E1:E16,6,4)"#, Want::Num(2.651818186945306)),
        ("B161", r#"=FORECAST.ETS.STAT(Q1:Q16,E1:E16,7,4)"#, Want::Num(3.9290852025679923)),
        ("B162", r#"=FORECAST.ETS.STAT(Q1:Q16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B163", r#"=FORECAST.ETS(16+1,Q1:Q16,E1:E16,4)"#, Want::Num(145.34607800420247)),
        ("B164", r#"=FORECAST.ETS(16+2,Q1:Q16,E1:E16,4)"#, Want::Num(138.40484833065545)),
        ("B165", r#"=FORECAST.ETS(16+4,Q1:Q16,E1:E16,4)"#, Want::Num(131.61724846910414)),
        ("B166", r#"=FORECAST.ETS(1,Q1:Q16,E1:E16,4)"#, Want::Num(111.73482543886833)),
        ("B167", r#"=FORECAST.ETS(2,Q1:Q16,E1:E16,4)"#, Want::Num(104.79359576532134)),
        ("B168", r#"=FORECAST.ETS(5,Q1:Q16,E1:E16,4)"#, Want::Num(120.13763858020187)),
        ("B169", r#"=FORECAST.ETS.STAT(R1:R16,E1:E16,1,4)"#, Want::Num(0.002)),
        ("B170", r#"=FORECAST.ETS.STAT(R1:R16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B171", r#"=FORECAST.ETS.STAT(R1:R16,E1:E16,3,4)"#, Want::Num(0.5)),
        ("B172", r#"=FORECAST.ETS.STAT(R1:R16,E1:E16,4,4)"#, Want::Num(0.24961048801484487)),
        ("B173", r#"=FORECAST.ETS.STAT(R1:R16,E1:E16,5,4)"#, Want::Num(0.01724725656444935)),
        ("B174", r#"=FORECAST.ETS.STAT(R1:R16,E1:E16,6,4)"#, Want::Num(2.301963389470236)),
        ("B175", r#"=FORECAST.ETS.STAT(R1:R16,E1:E16,7,4)"#, Want::Num(3.810772485613295)),
        ("B176", r#"=FORECAST.ETS.STAT(R1:R16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B177", r#"=FORECAST.ETS(16+1,R1:R16,E1:E16,4)"#, Want::Num(150.00980377200128)),
        ("B178", r#"=FORECAST.ETS(16+2,R1:R16,E1:E16,4)"#, Want::Num(138.04798671162337)),
        ("B179", r#"=FORECAST.ETS(16+4,R1:R16,E1:E16,4)"#, Want::Num(130.03036166569473)),
        ("B180", r#"=FORECAST.ETS(1,R1:R16,E1:E16,4)"#, Want::Num(115.86038672413774)),
        ("B181", r#"=FORECAST.ETS(2,R1:R16,E1:E16,4)"#, Want::Num(103.8985696637598)),
        ("B182", r#"=FORECAST.ETS(5,R1:R16,E1:E16,4)"#, Want::Num(124.39774098610363)),
        ("B183", r#"=FORECAST.ETS.STAT(S1:S16,E1:E16,1,4)"#, Want::Num(0.251)),
        ("B184", r#"=FORECAST.ETS.STAT(S1:S16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B185", r#"=FORECAST.ETS.STAT(S1:S16,E1:E16,3,4)"#, Want::Num(0.001)),
        ("B186", r#"=FORECAST.ETS.STAT(S1:S16,E1:E16,4,4)"#, Want::Num(0.28859287666819144)),
        ("B187", r#"=FORECAST.ETS.STAT(S1:S16,E1:E16,5,4)"#, Want::Num(0.020667594382858114)),
        ("B188", r#"=FORECAST.ETS.STAT(S1:S16,E1:E16,6,4)"#, Want::Num(2.661467640384432)),
        ("B189", r#"=FORECAST.ETS.STAT(S1:S16,E1:E16,7,4)"#, Want::Num(4.040683153103001)),
        ("B190", r#"=FORECAST.ETS.STAT(S1:S16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B191", r#"=FORECAST.ETS(16+1,S1:S16,E1:E16,4)"#, Want::Num(145.73837163771188)),
        ("B192", r#"=FORECAST.ETS(16+2,S1:S16,E1:E16,4)"#, Want::Num(139.52902284487755)),
        ("B193", r#"=FORECAST.ETS(16+4,S1:S16,E1:E16,4)"#, Want::Num(131.21231323642962)),
        ("B194", r#"=FORECAST.ETS(1,S1:S16,E1:E16,4)"#, Want::Num(111.2012831470294)),
        ("B195", r#"=FORECAST.ETS(2,S1:S16,E1:E16,4)"#, Want::Num(104.99193435419508)),
        ("B196", r#"=FORECAST.ETS(5,S1:S16,E1:E16,4)"#, Want::Num(119.83555526970001)),
        ("B197", r#"=FORECAST.ETS.STAT(T1:T16,E1:E16,1,4)"#, Want::Num(0.75)),
        ("B198", r#"=FORECAST.ETS.STAT(T1:T16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B199", r#"=FORECAST.ETS.STAT(T1:T16,E1:E16,3,4)"#, Want::Num(0.249)),
        ("B200", r#"=FORECAST.ETS.STAT(T1:T16,E1:E16,4,4)"#, Want::Num(0.4761609275145076)),
        ("B201", r#"=FORECAST.ETS.STAT(T1:T16,E1:E16,5,4)"#, Want::Num(0.03432757769663105)),
        ("B202", r#"=FORECAST.ETS.STAT(T1:T16,E1:E16,6,4)"#, Want::Num(4.391261887078237)),
        ("B203", r#"=FORECAST.ETS.STAT(T1:T16,E1:E16,7,4)"#, Want::Num(7.372666960145523)),
        ("B204", r#"=FORECAST.ETS.STAT(T1:T16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B205", r#"=FORECAST.ETS(16+1,T1:T16,E1:E16,4)"#, Want::Num(147.80225248024996)),
        ("B206", r#"=FORECAST.ETS(16+2,T1:T16,E1:E16,4)"#, Want::Num(140.65631626068262)),
        ("B207", r#"=FORECAST.ETS(16+4,T1:T16,E1:E16,4)"#, Want::Num(129.7205882352941)),
        ("B208", r#"=FORECAST.ETS(1,T1:T16,E1:E16,4)"#, Want::Num(112.91989953907348)),
        ("B209", r#"=FORECAST.ETS(2,T1:T16,E1:E16,4)"#, Want::Num(105.77396331950614)),
        ("B210", r#"=FORECAST.ETS(5,T1:T16,E1:E16,4)"#, Want::Num(121.6404877743676)),
        ("B211", r#"=FORECAST.ETS.STAT(U1:U16,E1:E16,1,4)"#, Want::Num(0.501)),
        ("B212", r#"=FORECAST.ETS.STAT(U1:U16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B213", r#"=FORECAST.ETS.STAT(U1:U16,E1:E16,3,4)"#, Want::Num(0.001)),
        ("B214", r#"=FORECAST.ETS.STAT(U1:U16,E1:E16,4,4)"#, Want::Num(0.2119984634495969)),
        ("B215", r#"=FORECAST.ETS.STAT(U1:U16,E1:E16,5,4)"#, Want::Num(0.015579464529228967)),
        ("B216", r#"=FORECAST.ETS.STAT(U1:U16,E1:E16,6,4)"#, Want::Num(1.9550969407018381)),
        ("B217", r#"=FORECAST.ETS.STAT(U1:U16,E1:E16,7,4)"#, Want::Num(3.9269363860889483)),
        ("B218", r#"=FORECAST.ETS.STAT(U1:U16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B219", r#"=FORECAST.ETS(16+1,U1:U16,E1:E16,4)"#, Want::Num(149.44886149659993)),
        ("B220", r#"=FORECAST.ETS(16+2,U1:U16,E1:E16,4)"#, Want::Num(142.67312389374197)),
        ("B221", r#"=FORECAST.ETS(16+4,U1:U16,E1:E16,4)"#, Want::Num(135.13194255251008)),
        ("B222", r#"=FORECAST.ETS(1,U1:U16,E1:E16,4)"#, Want::Num(113.85694854069047)),
        ("B223", r#"=FORECAST.ETS(2,U1:U16,E1:E16,4)"#, Want::Num(107.08121093783247)),
        ("B224", r#"=FORECAST.ETS(5,U1:U16,E1:E16,4)"#, Want::Num(122.75492677966784)),
        ("B225", r#"=FORECAST.ETS.STAT(V1:V12,E1:E12,1,3)"#, Want::Num(0.75)),
        ("B226", r#"=FORECAST.ETS.STAT(V1:V12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B227", r#"=FORECAST.ETS.STAT(V1:V12,E1:E12,3,3)"#, Want::Num(0.249)),
        ("B228", r#"=FORECAST.ETS.STAT(V1:V12,E1:E12,4,3)"#, Want::Num(0.150900880249342)),
        ("B229", r#"=FORECAST.ETS.STAT(V1:V12,E1:E12,5,3)"#, Want::Num(0.012159447710737837)),
        ("B230", r#"=FORECAST.ETS.STAT(V1:V12,E1:E12,6,3)"#, Want::Num(1.4443369966722734)),
        ("B231", r#"=FORECAST.ETS.STAT(V1:V12,E1:E12,7,3)"#, Want::Num(1.503707438607059)),
        ("B232", r#"=FORECAST.ETS.STAT(V1:V12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B233", r#"=FORECAST.ETS(12+1,V1:V12,E1:E12,3)"#, Want::Num(133.25032997908318)),
        ("B234", r#"=FORECAST.ETS(12+2,V1:V12,E1:E12,3)"#, Want::Num(123.032743598579)),
        ("B235", r#"=FORECAST.ETS(12+3,V1:V12,E1:E12,3)"#, Want::Num(122.18203695384513)),
        ("B236", r#"=FORECAST.ETS(1,V1:V12,E1:E12,3)"#, Want::Num(112.5176364096374)),
        ("B237", r#"=FORECAST.ETS(2,V1:V12,E1:E12,3)"#, Want::Num(102.30005002913322)),
        ("B238", r#"=FORECAST.ETS(4,V1:V12,E1:E12,3)"#, Want::Num(117.70080980199884)),
        ("B239", r#"=FORECAST.ETS.STAT(W1:W12,E1:E12,1,3)"#, Want::Num(0.002)),
        ("B240", r#"=FORECAST.ETS.STAT(W1:W12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B241", r#"=FORECAST.ETS.STAT(W1:W12,E1:E12,3,3)"#, Want::Num(0.125)),
        ("B242", r#"=FORECAST.ETS.STAT(W1:W12,E1:E12,4,3)"#, Want::Num(0.248345159335002)),
        ("B243", r#"=FORECAST.ETS.STAT(W1:W12,E1:E12,5,3)"#, Want::Num(0.017816696738501985)),
        ("B244", r#"=FORECAST.ETS.STAT(W1:W12,E1:E12,6,3)"#, Want::Num(2.093194914395017)),
        ("B245", r#"=FORECAST.ETS.STAT(W1:W12,E1:E12,7,3)"#, Want::Num(2.1538230130408835)),
        ("B246", r#"=FORECAST.ETS.STAT(W1:W12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B247", r#"=FORECAST.ETS(12+1,W1:W12,E1:E12,3)"#, Want::Num(128.6970443452718)),
        ("B248", r#"=FORECAST.ETS(12+2,W1:W12,E1:E12,3)"#, Want::Num(123.27134806466707)),
        ("B249", r#"=FORECAST.ETS(12+3,W1:W12,E1:E12,3)"#, Want::Num(119.80014187937738)),
        ("B250", r#"=FORECAST.ETS(1,W1:W12,E1:E12,3)"#, Want::Num(108.66613542194627)),
        ("B251", r#"=FORECAST.ETS(2,W1:W12,E1:E12,3)"#, Want::Num(103.24043914134153)),
        ("B252", r#"=FORECAST.ETS(4,W1:W12,E1:E12,3)"#, Want::Num(113.67386265277766)),
        ("B253", r#"=FORECAST.ETS.STAT(X1:X12,E1:E12,1,3)"#, Want::Num(0.126)),
        ("B254", r#"=FORECAST.ETS.STAT(X1:X12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B255", r#"=FORECAST.ETS.STAT(X1:X12,E1:E12,3,3)"#, Want::Num(0.001)),
        ("B256", r#"=FORECAST.ETS.STAT(X1:X12,E1:E12,4,3)"#, Want::Num(0.32930026281564634)),
        ("B257", r#"=FORECAST.ETS.STAT(X1:X12,E1:E12,5,3)"#, Want::Num(0.022830498872959556)),
        ("B258", r#"=FORECAST.ETS.STAT(X1:X12,E1:E12,6,3)"#, Want::Num(2.68144499721312)),
        ("B259", r#"=FORECAST.ETS.STAT(X1:X12,E1:E12,7,3)"#, Want::Num(2.703325126638768)),
        ("B260", r#"=FORECAST.ETS.STAT(X1:X12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B261", r#"=FORECAST.ETS(12+1,X1:X12,E1:E12,3)"#, Want::Num(128.4541722460487)),
        ("B262", r#"=FORECAST.ETS(12+2,X1:X12,E1:E12,3)"#, Want::Num(119.0783594884438)),
        ("B263", r#"=FORECAST.ETS(12+3,X1:X12,E1:E12,3)"#, Want::Num(123.6924314398535)),
        ("B264", r#"=FORECAST.ETS(1,X1:X12,E1:E12,3)"#, Want::Num(108.97435729924251)),
        ("B265", r#"=FORECAST.ETS(2,X1:X12,E1:E12,3)"#, Want::Num(99.59854454163761)),
        ("B266", r#"=FORECAST.ETS(4,X1:X12,E1:E12,3)"#, Want::Num(113.84431103594406)),
        ("B267", r#"=FORECAST.ETS.STAT(Y1:Y12,E1:E12,1,3)"#, Want::Num(0.501)),
        ("B268", r#"=FORECAST.ETS.STAT(Y1:Y12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B269", r#"=FORECAST.ETS.STAT(Y1:Y12,E1:E12,3,3)"#, Want::Num(0.001)),
        ("B270", r#"=FORECAST.ETS.STAT(Y1:Y12,E1:E12,4,3)"#, Want::Num(0.1883089373320853)),
        ("B271", r#"=FORECAST.ETS.STAT(Y1:Y12,E1:E12,5,3)"#, Want::Num(0.01724319084012302)),
        ("B272", r#"=FORECAST.ETS.STAT(Y1:Y12,E1:E12,6,3)"#, Want::Num(2.0713983106529383)),
        ("B273", r#"=FORECAST.ETS.STAT(Y1:Y12,E1:E12,7,3)"#, Want::Num(2.3183968303799394)),
        ("B274", r#"=FORECAST.ETS.STAT(Y1:Y12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B275", r#"=FORECAST.ETS(12+1,Y1:Y12,E1:E12,3)"#, Want::Num(135.48607862680566)),
        ("B276", r#"=FORECAST.ETS(12+2,Y1:Y12,E1:E12,3)"#, Want::Num(122.27686715347603)),
        ("B277", r#"=FORECAST.ETS(12+3,Y1:Y12,E1:E12,3)"#, Want::Num(122.22387557364844)),
        ("B278", r#"=FORECAST.ETS(1,Y1:Y12,E1:E12,3)"#, Want::Num(112.08713694964877)),
        ("B279", r#"=FORECAST.ETS(2,Y1:Y12,E1:E12,3)"#, Want::Num(98.87792547631915)),
        ("B280", r#"=FORECAST.ETS(4,Y1:Y12,E1:E12,3)"#, Want::Num(117.93687236893798)),
        ("B281", r#"=FORECAST.ETS.STAT(Z1:Z12,E1:E12,1,3)"#, Want::Num(0.002)),
        ("B282", r#"=FORECAST.ETS.STAT(Z1:Z12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B283", r#"=FORECAST.ETS.STAT(Z1:Z12,E1:E12,3,3)"#, Want::Num(0.125)),
        ("B284", r#"=FORECAST.ETS.STAT(Z1:Z12,E1:E12,4,3)"#, Want::Num(0.15746304467438826)),
        ("B285", r#"=FORECAST.ETS.STAT(Z1:Z12,E1:E12,5,3)"#, Want::Num(0.011133666178015235)),
        ("B286", r#"=FORECAST.ETS.STAT(Z1:Z12,E1:E12,6,3)"#, Want::Num(1.3271885193984154)),
        ("B287", r#"=FORECAST.ETS.STAT(Z1:Z12,E1:E12,7,3)"#, Want::Num(1.7779009787115503)),
        ("B288", r#"=FORECAST.ETS.STAT(Z1:Z12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B289", r#"=FORECAST.ETS(12+1,Z1:Z12,E1:E12,3)"#, Want::Num(130.69906361853043)),
        ("B290", r#"=FORECAST.ETS(12+2,Z1:Z12,E1:E12,3)"#, Want::Num(125.50793723722768)),
        ("B291", r#"=FORECAST.ETS(12+3,Z1:Z12,E1:E12,3)"#, Want::Num(122.03201410052341)),
        ("B292", r#"=FORECAST.ETS(1,Z1:Z12,E1:E12,3)"#, Want::Num(108.28382631110614)),
        ("B293", r#"=FORECAST.ETS(2,Z1:Z12,E1:E12,3)"#, Want::Num(103.09269992980339)),
        ("B294", r#"=FORECAST.ETS(4,Z1:Z12,E1:E12,3)"#, Want::Num(113.88763563796222)),
        ("B295", r#"=FORECAST.ETS.STAT(AA1:AA12,E1:E12,1,3)"#, Want::Num(0.002)),
        ("B296", r#"=FORECAST.ETS.STAT(AA1:AA12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B297", r#"=FORECAST.ETS.STAT(AA1:AA12,E1:E12,3,3)"#, Want::Num(0.125)),
        ("B298", r#"=FORECAST.ETS.STAT(AA1:AA12,E1:E12,4,3)"#, Want::Num(0.2932468535451644)),
        ("B299", r#"=FORECAST.ETS.STAT(AA1:AA12,E1:E12,5,3)"#, Want::Num(0.020457863386734495)),
        ("B300", r#"=FORECAST.ETS.STAT(AA1:AA12,E1:E12,6,3)"#, Want::Num(2.3878672360106243)),
        ("B301", r#"=FORECAST.ETS.STAT(AA1:AA12,E1:E12,7,3)"#, Want::Num(2.595903556796828)),
        ("B302", r#"=FORECAST.ETS.STAT(AA1:AA12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B303", r#"=FORECAST.ETS(12+1,AA1:AA12,E1:E12,3)"#, Want::Num(130.27893582356006)),
        ("B304", r#"=FORECAST.ETS(12+2,AA1:AA12,E1:E12,3)"#, Want::Num(121.17685853326124)),
        ("B305", r#"=FORECAST.ETS(12+3,AA1:AA12,E1:E12,3)"#, Want::Num(124.9622170443736)),
        ("B306", r#"=FORECAST.ETS(1,AA1:AA12,E1:E12,3)"#, Want::Num(108.35876934931368)),
        ("B307", r#"=FORECAST.ETS(2,AA1:AA12,E1:E12,3)"#, Want::Num(99.25669205901485)),
        ("B308", r#"=FORECAST.ETS(4,AA1:AA12,E1:E12,3)"#, Want::Num(113.83881096787528)),
        ("B309", r#"=FORECAST.ETS.STAT(AB1:AB12,E1:E12,1,3)"#, Want::Num(0.126)),
        ("B310", r#"=FORECAST.ETS.STAT(AB1:AB12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B311", r#"=FORECAST.ETS.STAT(AB1:AB12,E1:E12,3,3)"#, Want::Num(0.001)),
        ("B312", r#"=FORECAST.ETS.STAT(AB1:AB12,E1:E12,4,3)"#, Want::Num(0.09453688325706656)),
        ("B313", r#"=FORECAST.ETS.STAT(AB1:AB12,E1:E12,5,3)"#, Want::Num(0.008689606502915254)),
        ("B314", r#"=FORECAST.ETS.STAT(AB1:AB12,E1:E12,6,3)"#, Want::Num(1.0399057158277323)),
        ("B315", r#"=FORECAST.ETS.STAT(AB1:AB12,E1:E12,7,3)"#, Want::Num(1.1198985132498884)),
        ("B316", r#"=FORECAST.ETS.STAT(AB1:AB12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B317", r#"=FORECAST.ETS(12+1,AB1:AB12,E1:E12,3)"#, Want::Num(133.5319176464505)),
        ("B318", r#"=FORECAST.ETS(12+2,AB1:AB12,E1:E12,3)"#, Want::Num(123.7551154359186)),
        ("B319", r#"=FORECAST.ETS(12+3,AB1:AB12,E1:E12,3)"#, Want::Num(123.81929513232329)),
        ("B320", r#"=FORECAST.ETS(1,AB1:AB12,E1:E12,3)"#, Want::Num(108.75952478412972)),
        ("B321", r#"=FORECAST.ETS(2,AB1:AB12,E1:E12,3)"#, Want::Num(98.98272257359784)),
        ("B322", r#"=FORECAST.ETS(4,AB1:AB12,E1:E12,3)"#, Want::Num(114.95262299970992)),
        ("B323", r#"=FORECAST.ETS.STAT(AC1:AC12,E1:E12,1,3)"#, Want::Num(0.002)),
        ("B324", r#"=FORECAST.ETS.STAT(AC1:AC12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B325", r#"=FORECAST.ETS.STAT(AC1:AC12,E1:E12,3,3)"#, Want::Num(0.125)),
        ("B326", r#"=FORECAST.ETS.STAT(AC1:AC12,E1:E12,4,3)"#, Want::Num(0.15701856234142092)),
        ("B327", r#"=FORECAST.ETS.STAT(AC1:AC12,E1:E12,5,3)"#, Want::Num(0.009204613583728222)),
        ("B328", r#"=FORECAST.ETS.STAT(AC1:AC12,E1:E12,6,3)"#, Want::Num(1.0991299363899465)),
        ("B329", r#"=FORECAST.ETS.STAT(AC1:AC12,E1:E12,7,3)"#, Want::Num(1.3527580073547647)),
        ("B330", r#"=FORECAST.ETS.STAT(AC1:AC12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B331", r#"=FORECAST.ETS(12+1,AC1:AC12,E1:E12,3)"#, Want::Num(133.30657757534334)),
        ("B332", r#"=FORECAST.ETS(12+2,AC1:AC12,E1:E12,3)"#, Want::Num(125.47898320477216)),
        ("B333", r#"=FORECAST.ETS(12+3,AC1:AC12,E1:E12,3)"#, Want::Num(123.9729678070477)),
        ("B334", r#"=FORECAST.ETS(1,AC1:AC12,E1:E12,3)"#, Want::Num(107.72305955256058)),
        ("B335", r#"=FORECAST.ETS(2,AC1:AC12,E1:E12,3)"#, Want::Num(99.89546518198941)),
        ("B336", r#"=FORECAST.ETS(4,AC1:AC12,E1:E12,3)"#, Want::Num(114.11893905825626)),
        ("B337", r#"=FORECAST.ETS.STAT(AD1:AD12,E1:E12,1,3)"#, Want::Num(0.002)),
        ("B338", r#"=FORECAST.ETS.STAT(AD1:AD12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B339", r#"=FORECAST.ETS.STAT(AD1:AD12,E1:E12,3,3)"#, Want::Num(0.125)),
        ("B340", r#"=FORECAST.ETS.STAT(AD1:AD12,E1:E12,4,3)"#, Want::Num(0.44605231395916883)),
        ("B341", r#"=FORECAST.ETS.STAT(AD1:AD12,E1:E12,5,3)"#, Want::Num(0.03078477269869922)),
        ("B342", r#"=FORECAST.ETS.STAT(AD1:AD12,E1:E12,6,3)"#, Want::Num(3.6321402708103747)),
        ("B343", r#"=FORECAST.ETS.STAT(AD1:AD12,E1:E12,7,3)"#, Want::Num(4.7261824414319396)),
        ("B344", r#"=FORECAST.ETS.STAT(AD1:AD12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B345", r#"=FORECAST.ETS(12+1,AD1:AD12,E1:E12,3)"#, Want::Num(133.72712726351816)),
        ("B346", r#"=FORECAST.ETS(12+2,AD1:AD12,E1:E12,3)"#, Want::Num(124.82880084987366)),
        ("B347", r#"=FORECAST.ETS(12+3,AD1:AD12,E1:E12,3)"#, Want::Num(126.02472764997448)),
        ("B348", r#"=FORECAST.ETS(1,AD1:AD12,E1:E12,3)"#, Want::Num(107.64846565051265)),
        ("B349", r#"=FORECAST.ETS(2,AD1:AD12,E1:E12,3)"#, Want::Num(98.75013923686815)),
        ("B350", r#"=FORECAST.ETS(4,AD1:AD12,E1:E12,3)"#, Want::Num(114.16813105376401)),
        ("B351", r#"=FORECAST.ETS.STAT(AE1:AE12,E1:E12,1,3)"#, Want::Num(0.126)),
        ("B352", r#"=FORECAST.ETS.STAT(AE1:AE12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B353", r#"=FORECAST.ETS.STAT(AE1:AE12,E1:E12,3,3)"#, Want::Num(0.001)),
        ("B354", r#"=FORECAST.ETS.STAT(AE1:AE12,E1:E12,4,3)"#, Want::Num(0.4210375350073368)),
        ("B355", r#"=FORECAST.ETS.STAT(AE1:AE12,E1:E12,5,3)"#, Want::Num(0.02733999100268114)),
        ("B356", r#"=FORECAST.ETS.STAT(AE1:AE12,E1:E12,6,3)"#, Want::Num(3.428448499345457)),
        ("B357", r#"=FORECAST.ETS.STAT(AE1:AE12,E1:E12,7,3)"#, Want::Num(4.401197497594589)),
        ("B358", r#"=FORECAST.ETS.STAT(AE1:AE12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B359", r#"=FORECAST.ETS(12+1,AE1:AE12,E1:E12,3)"#, Want::Num(135.14617186510475)),
        ("B360", r#"=FORECAST.ETS(12+2,AE1:AE12,E1:E12,3)"#, Want::Num(125.57186833184664)),
        ("B361", r#"=FORECAST.ETS(12+3,AE1:AE12,E1:E12,3)"#, Want::Num(125.83863917324533)),
        ("B362", r#"=FORECAST.ETS(1,AE1:AE12,E1:E12,3)"#, Want::Num(107.93627844975913)),
        ("B363", r#"=FORECAST.ETS(2,AE1:AE12,E1:E12,3)"#, Want::Num(98.36197491650101)),
        ("B364", r#"=FORECAST.ETS(4,AE1:AE12,E1:E12,3)"#, Want::Num(114.73875180359553)),
        ("B365", r#"=FORECAST.ETS.STAT(AF1:AF12,E1:E12,1,3)"#, Want::Num(0.126)),
        ("B366", r#"=FORECAST.ETS.STAT(AF1:AF12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B367", r#"=FORECAST.ETS.STAT(AF1:AF12,E1:E12,3,3)"#, Want::Num(0.001)),
        ("B368", r#"=FORECAST.ETS.STAT(AF1:AF12,E1:E12,4,3)"#, Want::Num(0.4185303106025755)),
        ("B369", r#"=FORECAST.ETS.STAT(AF1:AF12,E1:E12,5,3)"#, Want::Num(0.027996126773514936)),
        ("B370", r#"=FORECAST.ETS.STAT(AF1:AF12,E1:E12,6,3)"#, Want::Num(3.4080325291924005)),
        ("B371", r#"=FORECAST.ETS.STAT(AF1:AF12,E1:E12,7,3)"#, Want::Num(4.3035001166465925)),
        ("B372", r#"=FORECAST.ETS.STAT(AF1:AF12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B373", r#"=FORECAST.ETS(12+1,AF1:AF12,E1:E12,3)"#, Want::Num(135.4736479233517)),
        ("B374", r#"=FORECAST.ETS(12+2,AF1:AF12,E1:E12,3)"#, Want::Num(126.81664195288349)),
        ("B375", r#"=FORECAST.ETS(12+3,AF1:AF12,E1:E12,3)"#, Want::Num(126.3084593376189)),
        ("B376", r#"=FORECAST.ETS(1,AF1:AF12,E1:E12,3)"#, Want::Num(107.46885476492422)),
        ("B377", r#"=FORECAST.ETS(2,AF1:AF12,E1:E12,3)"#, Want::Num(98.81184879445601)),
        ("B378", r#"=FORECAST.ETS(4,AF1:AF12,E1:E12,3)"#, Want::Num(114.47005305453108)),
        ("B379", r#"=FORECAST.ETS.STAT(AG1:AG12,E1:E12,1,3)"#, Want::Num(0.002)),
        ("B380", r#"=FORECAST.ETS.STAT(AG1:AG12,E1:E12,2,3)"#, Want::Num(0.001)),
        ("B381", r#"=FORECAST.ETS.STAT(AG1:AG12,E1:E12,3,3)"#, Want::Num(0.75)),
        ("B382", r#"=FORECAST.ETS.STAT(AG1:AG12,E1:E12,4,3)"#, Want::Num(0.3971999198939275)),
        ("B383", r#"=FORECAST.ETS.STAT(AG1:AG12,E1:E12,5,3)"#, Want::Num(0.0266771808366694)),
        ("B384", r#"=FORECAST.ETS.STAT(AG1:AG12,E1:E12,6,3)"#, Want::Num(3.2343422048505523)),
        ("B385", r#"=FORECAST.ETS.STAT(AG1:AG12,E1:E12,7,3)"#, Want::Num(4.447602139951717)),
        ("B386", r#"=FORECAST.ETS.STAT(AG1:AG12,E1:E12,8,3)"#, Want::Num(1.0)),
        ("B387", r#"=FORECAST.ETS(12+1,AG1:AG12,E1:E12,3)"#, Want::Num(133.5079459943784)),
        ("B388", r#"=FORECAST.ETS(12+2,AG1:AG12,E1:E12,3)"#, Want::Num(124.51797023788319)),
        ("B389", r#"=FORECAST.ETS(12+3,AG1:AG12,E1:E12,3)"#, Want::Num(132.02946047956178)),
        ("B390", r#"=FORECAST.ETS(1,AG1:AG12,E1:E12,3)"#, Want::Num(104.93617720994318)),
        ("B391", r#"=FORECAST.ETS(2,AG1:AG12,E1:E12,3)"#, Want::Num(95.946201453448)),
        ("B392", r#"=FORECAST.ETS(4,AG1:AG12,E1:E12,3)"#, Want::Num(112.07911940605199)),
        ("B393", r#"=FORECAST.ETS.STAT(AH1:AH24,E1:E24,1,2)"#, Want::Num(0.002)),
        ("B394", r#"=FORECAST.ETS.STAT(AH1:AH24,E1:E24,2,2)"#, Want::Num(0.001)),
        ("B395", r#"=FORECAST.ETS.STAT(AH1:AH24,E1:E24,3,2)"#, Want::Num(0.25)),
        ("B396", r#"=FORECAST.ETS.STAT(AH1:AH24,E1:E24,4,2)"#, Want::Num(0.12331539159131885)),
        ("B397", r#"=FORECAST.ETS.STAT(AH1:AH24,E1:E24,5,2)"#, Want::Num(0.013126955585062898)),
        ("B398", r#"=FORECAST.ETS.STAT(AH1:AH24,E1:E24,6,2)"#, Want::Num(1.6820043248210763)),
        ("B399", r#"=FORECAST.ETS.STAT(AH1:AH24,E1:E24,7,2)"#, Want::Num(2.1504519947406004)),
        ("B400", r#"=FORECAST.ETS.STAT(AH1:AH24,E1:E24,8,2)"#, Want::Num(1.0)),
        ("B401", r#"=FORECAST.ETS(24+1,AH1:AH24,E1:E24,2)"#, Want::Num(143.43567403346978)),
        ("B402", r#"=FORECAST.ETS(24+2,AH1:AH24,E1:E24,2)"#, Want::Num(133.83683523757503)),
        ("B403", r#"=FORECAST.ETS(24+2,AH1:AH24,E1:E24,2)"#, Want::Num(133.83683523757503)),
        ("B404", r#"=FORECAST.ETS(1,AH1:AH24,E1:E24,2)"#, Want::Num(104.7979804280556)),
        ("B405", r#"=FORECAST.ETS(2,AH1:AH24,E1:E24,2)"#, Want::Num(95.19914163216085)),
        ("B406", r#"=FORECAST.ETS(3,AH1:AH24,E1:E24,2)"#, Want::Num(108.01778822850677)),
        ("B407", r#"=FORECAST.ETS.STAT(AI1:AI24,E1:E24,1,2)"#, Want::Num(0.002)),
        ("B408", r#"=FORECAST.ETS.STAT(AI1:AI24,E1:E24,2,2)"#, Want::Num(0.001)),
        ("B409", r#"=FORECAST.ETS.STAT(AI1:AI24,E1:E24,3,2)"#, Want::Num(0.125)),
        ("B410", r#"=FORECAST.ETS.STAT(AI1:AI24,E1:E24,4,2)"#, Want::Num(0.13822223258342003)),
        ("B411", r#"=FORECAST.ETS.STAT(AI1:AI24,E1:E24,5,2)"#, Want::Num(0.015214564269744999)),
        ("B412", r#"=FORECAST.ETS.STAT(AI1:AI24,E1:E24,6,2)"#, Want::Num(1.89824541213456)),
        ("B413", r#"=FORECAST.ETS.STAT(AI1:AI24,E1:E24,7,2)"#, Want::Num(2.2992927464720134)),
        ("B414", r#"=FORECAST.ETS.STAT(AI1:AI24,E1:E24,8,2)"#, Want::Num(1.0)),
        ("B415", r#"=FORECAST.ETS(24+1,AI1:AI24,E1:E24,2)"#, Want::Num(143.0942521580049)),
        ("B416", r#"=FORECAST.ETS(24+2,AI1:AI24,E1:E24,2)"#, Want::Num(131.60590174881145)),
        ("B417", r#"=FORECAST.ETS(24+2,AI1:AI24,E1:E24,2)"#, Want::Num(131.60590174881145)),
        ("B418", r#"=FORECAST.ETS(1,AI1:AI24,E1:E24,2)"#, Want::Num(105.47617644418764)),
        ("B419", r#"=FORECAST.ETS(2,AI1:AI24,E1:E24,2)"#, Want::Num(93.98782603499421)),
        ("B420", r#"=FORECAST.ETS(3,AI1:AI24,E1:E24,2)"#, Want::Num(108.61101608700574)),
        ("B421", r#"=FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,1,2)"#, Want::Num(0.126)),
        ("B422", r#"=FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,2,2)"#, Want::Num(0.001)),
        ("B423", r#"=FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,3,2)"#, Want::Num(0.001)),
        ("B424", r#"=FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,4,2)"#, Want::Num(0.1315493556895141)),
        ("B425", r#"=FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,5,2)"#, Want::Num(0.01219617471526912)),
        ("B426", r#"=FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,6,2)"#, Want::Num(1.5033178476721187)),
        ("B427", r#"=FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,7,2)"#, Want::Num(2.005934845899789)),
        ("B428", r#"=FORECAST.ETS.STAT(AJ1:AJ24,E1:E24,8,2)"#, Want::Num(1.0)),
        ("B429", r#"=FORECAST.ETS(24+1,AJ1:AJ24,E1:E24,2)"#, Want::Num(139.92819608496578)),
        ("B430", r#"=FORECAST.ETS(24+2,AJ1:AJ24,E1:E24,2)"#, Want::Num(129.52379249860206)),
        ("B431", r#"=FORECAST.ETS(24+2,AJ1:AJ24,E1:E24,2)"#, Want::Num(129.52379249860206)),
        ("B432", r#"=FORECAST.ETS(1,AJ1:AJ24,E1:E24,2)"#, Want::Num(106.62842350562673)),
        ("B433", r#"=FORECAST.ETS(2,AJ1:AJ24,E1:E24,2)"#, Want::Num(96.22401991926303)),
        ("B434", r#"=FORECAST.ETS(3,AJ1:AJ24,E1:E24,2)"#, Want::Num(109.40340455390498)),
        ("B435", r#"=FORECAST.ETS.STAT(AK1:AK24,E1:E24,1,3)"#, Want::Num(0.251)),
        ("B436", r#"=FORECAST.ETS.STAT(AK1:AK24,E1:E24,2,3)"#, Want::Num(0.001)),
        ("B437", r#"=FORECAST.ETS.STAT(AK1:AK24,E1:E24,3,3)"#, Want::Num(0.001)),
        ("B438", r#"=FORECAST.ETS.STAT(AK1:AK24,E1:E24,4,3)"#, Want::Num(0.23978858771432474)),
        ("B439", r#"=FORECAST.ETS.STAT(AK1:AK24,E1:E24,5,3)"#, Want::Num(0.01848963189478037)),
        ("B440", r#"=FORECAST.ETS.STAT(AK1:AK24,E1:E24,6,3)"#, Want::Num(2.3663194223462827)),
        ("B441", r#"=FORECAST.ETS.STAT(AK1:AK24,E1:E24,7,3)"#, Want::Num(2.636697107105658)),
        ("B442", r#"=FORECAST.ETS.STAT(AK1:AK24,E1:E24,8,3)"#, Want::Num(1.0)),
        ("B443", r#"=FORECAST.ETS(24+1,AK1:AK24,E1:E24,3)"#, Want::Num(143.643586256923)),
        ("B444", r#"=FORECAST.ETS(24+2,AK1:AK24,E1:E24,3)"#, Want::Num(132.74736254668923)),
        ("B445", r#"=FORECAST.ETS(24+3,AK1:AK24,E1:E24,3)"#, Want::Num(134.76119902927942)),
        ("B446", r#"=FORECAST.ETS(1,AK1:AK24,E1:E24,3)"#, Want::Num(109.48627608301642)),
        ("B447", r#"=FORECAST.ETS(2,AK1:AK24,E1:E24,3)"#, Want::Num(98.59005237278267)),
        ("B448", r#"=FORECAST.ETS(4,AK1:AK24,E1:E24,3)"#, Want::Num(113.75593985475474)),
        ("B449", r#"=FORECAST.ETS.STAT(AL1:AL24,E1:E24,1,3)"#, Want::Num(0.126)),
        ("B450", r#"=FORECAST.ETS.STAT(AL1:AL24,E1:E24,2,3)"#, Want::Num(0.001)),
        ("B451", r#"=FORECAST.ETS.STAT(AL1:AL24,E1:E24,3,3)"#, Want::Num(0.001)),
        ("B452", r#"=FORECAST.ETS.STAT(AL1:AL24,E1:E24,4,3)"#, Want::Num(0.2146015884944668)),
        ("B453", r#"=FORECAST.ETS.STAT(AL1:AL24,E1:E24,5,3)"#, Want::Num(0.015112199670567086)),
        ("B454", r#"=FORECAST.ETS.STAT(AL1:AL24,E1:E24,6,3)"#, Want::Num(1.9308318064242878)),
        ("B455", r#"=FORECAST.ETS.STAT(AL1:AL24,E1:E24,7,3)"#, Want::Num(2.309841614923612)),
        ("B456", r#"=FORECAST.ETS.STAT(AL1:AL24,E1:E24,8,3)"#, Want::Num(1.0)),
        ("B457", r#"=FORECAST.ETS(24+1,AL1:AL24,E1:E24,3)"#, Want::Num(144.71794048667203)),
        ("B458", r#"=FORECAST.ETS(24+2,AL1:AL24,E1:E24,3)"#, Want::Num(136.53664084400728)),
        ("B459", r#"=FORECAST.ETS(24+3,AL1:AL24,E1:E24,3)"#, Want::Num(132.82389103825577)),
        ("B460", r#"=FORECAST.ETS(1,AL1:AL24,E1:E24,3)"#, Want::Num(107.58089549955254)),
        ("B461", r#"=FORECAST.ETS(2,AL1:AL24,E1:E24,3)"#, Want::Num(99.39959585688779)),
        ("B462", r#"=FORECAST.ETS(4,AL1:AL24,E1:E24,3)"#, Want::Num(112.22302612294249)),
        ("B463", r#"=FORECAST.ETS.STAT(AM1:AM24,E1:E24,1,3)"#, Want::Num(0.251)),
        ("B464", r#"=FORECAST.ETS.STAT(AM1:AM24,E1:E24,2,3)"#, Want::Num(0.25)),
        ("B465", r#"=FORECAST.ETS.STAT(AM1:AM24,E1:E24,3,3)"#, Want::Num(0.001)),
        ("B466", r#"=FORECAST.ETS.STAT(AM1:AM24,E1:E24,4,3)"#, Want::Num(0.32447553148265623)),
        ("B467", r#"=FORECAST.ETS.STAT(AM1:AM24,E1:E24,5,3)"#, Want::Num(0.02303054916600343)),
        ("B468", r#"=FORECAST.ETS.STAT(AM1:AM24,E1:E24,6,3)"#, Want::Num(2.941695168421761)),
        ("B469", r#"=FORECAST.ETS.STAT(AM1:AM24,E1:E24,7,3)"#, Want::Num(3.395878182771454)),
        ("B470", r#"=FORECAST.ETS.STAT(AM1:AM24,E1:E24,8,3)"#, Want::Num(1.0)),
        ("B471", r#"=FORECAST.ETS(24+1,AM1:AM24,E1:E24,3)"#, Want::Num(147.24024238343338)),
        ("B472", r#"=FORECAST.ETS(24+2,AM1:AM24,E1:E24,3)"#, Want::Num(137.2923559903948)),
        ("B473", r#"=FORECAST.ETS(24+3,AM1:AM24,E1:E24,3)"#, Want::Num(140.3984014530172)),
        ("B474", r#"=FORECAST.ETS(1,AM1:AM24,E1:E24,3)"#, Want::Num(62.97867058163288)),
        ("B475", r#"=FORECAST.ETS(2,AM1:AM24,E1:E24,3)"#, Want::Num(53.030784188594296)),
        ("B476", r#"=FORECAST.ETS(4,AM1:AM24,E1:E24,3)"#, Want::Num(73.51136705685795)),
        ("B477", r#"=FORECAST.ETS.STAT(AN1:AN24,E1:E24,1,4)"#, Want::Num(0.751)),
        ("B478", r#"=FORECAST.ETS.STAT(AN1:AN24,E1:E24,2,4)"#, Want::Num(0.001)),
        ("B479", r#"=FORECAST.ETS.STAT(AN1:AN24,E1:E24,3,4)"#, Want::Num(0.001)),
        ("B480", r#"=FORECAST.ETS.STAT(AN1:AN24,E1:E24,4,4)"#, Want::Num(0.3391369498250409)),
        ("B481", r#"=FORECAST.ETS.STAT(AN1:AN24,E1:E24,5,4)"#, Want::Num(0.022611919208697567)),
        ("B482", r#"=FORECAST.ETS.STAT(AN1:AN24,E1:E24,6,4)"#, Want::Num(2.8905853436980475)),
        ("B483", r#"=FORECAST.ETS.STAT(AN1:AN24,E1:E24,7,4)"#, Want::Num(3.4884698255222153)),
        ("B484", r#"=FORECAST.ETS.STAT(AN1:AN24,E1:E24,8,4)"#, Want::Num(1.0)),
        ("B485", r#"=FORECAST.ETS(24+1,AN1:AN24,E1:E24,4)"#, Want::Num(146.62621713357615)),
        ("B486", r#"=FORECAST.ETS(24+2,AN1:AN24,E1:E24,4)"#, Want::Num(139.11332077848266)),
        ("B487", r#"=FORECAST.ETS(24+4,AN1:AN24,E1:E24,4)"#, Want::Num(132.85659502825138)),
        ("B488", r#"=FORECAST.ETS(1,AN1:AN24,E1:E24,4)"#, Want::Num(112.76131909134892)),
        ("B489", r#"=FORECAST.ETS(2,AN1:AN24,E1:E24,4)"#, Want::Num(105.24842273625546)),
        ("B490", r#"=FORECAST.ETS(5,AN1:AN24,E1:E24,4)"#, Want::Num(118.40546876505346)),
        ("B491", r#"=FORECAST.ETS.STAT(AO1:AO24,E1:E24,1,4)"#, Want::Num(0.126)),
        ("B492", r#"=FORECAST.ETS.STAT(AO1:AO24,E1:E24,2,4)"#, Want::Num(0.001)),
        ("B493", r#"=FORECAST.ETS.STAT(AO1:AO24,E1:E24,3,4)"#, Want::Num(0.001)),
        ("B494", r#"=FORECAST.ETS.STAT(AO1:AO24,E1:E24,4,4)"#, Want::Num(0.23931327324853005)),
        ("B495", r#"=FORECAST.ETS.STAT(AO1:AO24,E1:E24,5,4)"#, Want::Num(0.017348089333401075)),
        ("B496", r#"=FORECAST.ETS.STAT(AO1:AO24,E1:E24,6,4)"#, Want::Num(2.1796652927476114)),
        ("B497", r#"=FORECAST.ETS.STAT(AO1:AO24,E1:E24,7,4)"#, Want::Num(2.6441114594189834)),
        ("B498", r#"=FORECAST.ETS.STAT(AO1:AO24,E1:E24,8,4)"#, Want::Num(1.0)),
        ("B499", r#"=FORECAST.ETS(24+1,AO1:AO24,E1:E24,4)"#, Want::Num(145.08507006348387)),
        ("B500", r#"=FORECAST.ETS(24+2,AO1:AO24,E1:E24,4)"#, Want::Num(137.40860595677952)),
        ("B501", r#"=FORECAST.ETS(24+4,AO1:AO24,E1:E24,4)"#, Want::Num(129.7361849790676)),
        ("B502", r#"=FORECAST.ETS(1,AO1:AO24,E1:E24,4)"#, Want::Num(112.41041565649675)),
        ("B503", r#"=FORECAST.ETS(2,AO1:AO24,E1:E24,4)"#, Want::Num(104.73395154979242)),
        ("B504", r#"=FORECAST.ETS(5,AO1:AO24,E1:E24,4)"#, Want::Num(117.85619139099461)),
        ("B505", r#"=FORECAST.ETS.STAT(AP1:AP24,E1:E24,1,4)"#, Want::Num(0.126)),
        ("B506", r#"=FORECAST.ETS.STAT(AP1:AP24,E1:E24,2,4)"#, Want::Num(0.001)),
        ("B507", r#"=FORECAST.ETS.STAT(AP1:AP24,E1:E24,3,4)"#, Want::Num(0.001)),
        ("B508", r#"=FORECAST.ETS.STAT(AP1:AP24,E1:E24,4,4)"#, Want::Num(0.21633173734754027)),
        ("B509", r#"=FORECAST.ETS.STAT(AP1:AP24,E1:E24,5,4)"#, Want::Num(0.016926062487607908)),
        ("B510", r#"=FORECAST.ETS.STAT(AP1:AP24,E1:E24,6,4)"#, Want::Num(2.137728419400579)),
        ("B511", r#"=FORECAST.ETS.STAT(AP1:AP24,E1:E24,7,4)"#, Want::Num(2.2132094394766297)),
        ("B512", r#"=FORECAST.ETS.STAT(AP1:AP24,E1:E24,8,4)"#, Want::Num(1.0)),
        ("B513", r#"=FORECAST.ETS(24+1,AP1:AP24,E1:E24,4)"#, Want::Num(148.34674799002084)),
        ("B514", r#"=FORECAST.ETS(24+2,AP1:AP24,E1:E24,4)"#, Want::Num(140.0241171412717)),
        ("B515", r#"=FORECAST.ETS(24+4,AP1:AP24,E1:E24,4)"#, Want::Num(131.8742593359956)),
        ("B516", r#"=FORECAST.ETS(1,AP1:AP24,E1:E24,4)"#, Want::Num(113.89576809108452)),
        ("B517", r#"=FORECAST.ETS(2,AP1:AP24,E1:E24,4)"#, Want::Num(105.57313724233538)),
        ("B518", r#"=FORECAST.ETS(5,AP1:AP24,E1:E24,4)"#, Want::Num(119.63759807424057)),
        ("B519", r#"=FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,1,6)"#, Want::Num(0.126)),
        ("B520", r#"=FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,2,6)"#, Want::Num(0.001)),
        ("B521", r#"=FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,3,6)"#, Want::Num(0.001)),
        ("B522", r#"=FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,4,6)"#, Want::Num(0.3097305362663094)),
        ("B523", r#"=FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,5,6)"#, Want::Num(0.012582327580168636)),
        ("B524", r#"=FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,6,6)"#, Want::Num(1.5607321722459315)),
        ("B525", r#"=FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,7,6)"#, Want::Num(2.2005452701731216)),
        ("B526", r#"=FORECAST.ETS.STAT(AQ1:AQ24,E1:E24,8,6)"#, Want::Num(1.0)),
        ("B527", r#"=FORECAST.ETS(24+1,AQ1:AQ24,E1:E24,6)"#, Want::Num(144.08924101620207)),
        ("B528", r#"=FORECAST.ETS(24+2,AQ1:AQ24,E1:E24,6)"#, Want::Num(144.56427716986593)),
        ("B529", r#"=FORECAST.ETS(24+6,AQ1:AQ24,E1:E24,6)"#, Want::Num(137.56474694213486)),
        ("B530", r#"=FORECAST.ETS(1,AQ1:AQ24,E1:E24,6)"#, Want::Num(106.29219451834757)),
        ("B531", r#"=FORECAST.ETS(2,AQ1:AQ24,E1:E24,6)"#, Want::Num(106.76723067201144)),
        ("B532", r#"=FORECAST.ETS(7,AQ1:AQ24,E1:E24,6)"#, Want::Num(115.74145614281119)),
        ("B533", r#"=FORECAST.ETS.STAT(AR1:AR24,E1:E24,1,6)"#, Want::Num(0.126)),
        ("B534", r#"=FORECAST.ETS.STAT(AR1:AR24,E1:E24,2,6)"#, Want::Num(0.125)),
        ("B535", r#"=FORECAST.ETS.STAT(AR1:AR24,E1:E24,3,6)"#, Want::Num(0.001)),
        ("B536", r#"=FORECAST.ETS.STAT(AR1:AR24,E1:E24,4,6)"#, Want::Num(0.43064323885311234)),
        ("B537", r#"=FORECAST.ETS.STAT(AR1:AR24,E1:E24,5,6)"#, Want::Num(0.018756271022817197)),
        ("B538", r#"=FORECAST.ETS.STAT(AR1:AR24,E1:E24,6,6)"#, Want::Num(2.330026004046109)),
        ("B539", r#"=FORECAST.ETS.STAT(AR1:AR24,E1:E24,7,6)"#, Want::Num(2.828267125104446)),
        ("B540", r#"=FORECAST.ETS.STAT(AR1:AR24,E1:E24,8,6)"#, Want::Num(1.0)),
        ("B541", r#"=FORECAST.ETS(24+1,AR1:AR24,E1:E24,6)"#, Want::Num(141.93197579868306)),
        ("B542", r#"=FORECAST.ETS(24+2,AR1:AR24,E1:E24,6)"#, Want::Num(140.2833062354129)),
        ("B543", r#"=FORECAST.ETS(24+6,AR1:AR24,E1:E24,6)"#, Want::Num(130.1644494372112)),
        ("B544", r#"=FORECAST.ETS(1,AR1:AR24,E1:E24,6)"#, Want::Num(125.02209140880596)),
        ("B545", r#"=FORECAST.ETS(2,AR1:AR24,E1:E24,6)"#, Want::Num(123.37342184553582)),
        ("B546", r#"=FORECAST.ETS(7,AR1:AR24,E1:E24,6)"#, Want::Num(129.24956250627523)),
        ("B547", r#"=FORECAST.ETS.STAT(AS1:AS24,E1:E24,1,6)"#, Want::Num(0.751)),
        ("B548", r#"=FORECAST.ETS.STAT(AS1:AS24,E1:E24,2,6)"#, Want::Num(0.001)),
        ("B549", r#"=FORECAST.ETS.STAT(AS1:AS24,E1:E24,3,6)"#, Want::Num(0.001)),
        ("B550", r#"=FORECAST.ETS.STAT(AS1:AS24,E1:E24,4,6)"#, Want::Num(0.46245332678242795)),
        ("B551", r#"=FORECAST.ETS.STAT(AS1:AS24,E1:E24,5,6)"#, Want::Num(0.02212234982365106)),
        ("B552", r#"=FORECAST.ETS.STAT(AS1:AS24,E1:E24,6,6)"#, Want::Num(2.739903831663949)),
        ("B553", r#"=FORECAST.ETS.STAT(AS1:AS24,E1:E24,7,6)"#, Want::Num(3.1299917082396242)),
        ("B554", r#"=FORECAST.ETS.STAT(AS1:AS24,E1:E24,8,6)"#, Want::Num(1.0)),
        ("B555", r#"=FORECAST.ETS(24+1,AS1:AS24,E1:E24,6)"#, Want::Num(148.03122173498645)),
        ("B556", r#"=FORECAST.ETS(24+2,AS1:AS24,E1:E24,6)"#, Want::Num(141.8520598211805)),
        ("B557", r#"=FORECAST.ETS(24+6,AS1:AS24,E1:E24,6)"#, Want::Num(134.58049102159012)),
        ("B558", r#"=FORECAST.ETS(1,AS1:AS24,E1:E24,6)"#, Want::Num(109.19367603823008)),
        ("B559", r#"=FORECAST.ETS(2,AS1:AS24,E1:E24,6)"#, Want::Num(103.01451412442412)),
        ("B560", r#"=FORECAST.ETS(7,AS1:AS24,E1:E24,6)"#, Want::Num(118.90306246241917)),
        ("B561", r#"=FORECAST.ETS.STAT(AT1:AT24,E1:E24,1,7)"#, Want::Num(0.251)),
        ("B562", r#"=FORECAST.ETS.STAT(AT1:AT24,E1:E24,2,7)"#, Want::Num(0.001)),
        ("B563", r#"=FORECAST.ETS.STAT(AT1:AT24,E1:E24,3,7)"#, Want::Num(0.001)),
        ("B564", r#"=FORECAST.ETS.STAT(AT1:AT24,E1:E24,4,7)"#, Want::Num(0.3294228956249011)),
        ("B565", r#"=FORECAST.ETS.STAT(AT1:AT24,E1:E24,5,7)"#, Want::Num(0.014791358773878823)),
        ("B566", r#"=FORECAST.ETS.STAT(AT1:AT24,E1:E24,6,7)"#, Want::Num(1.8707690940469837)),
        ("B567", r#"=FORECAST.ETS.STAT(AT1:AT24,E1:E24,7,7)"#, Want::Num(2.574573404444216)),
        ("B568", r#"=FORECAST.ETS.STAT(AT1:AT24,E1:E24,8,7)"#, Want::Num(1.0)),
        ("B569", r#"=FORECAST.ETS(24+1,AT1:AT24,E1:E24,7)"#, Want::Num(138.12618907583837)),
        ("B570", r#"=FORECAST.ETS(24+2,AT1:AT24,E1:E24,7)"#, Want::Num(135.48329735910218)),
        ("B571", r#"=FORECAST.ETS(24+7,AT1:AT24,E1:E24,7)"#, Want::Num(146.93740996943635)),
        ("B572", r#"=FORECAST.ETS(1,AT1:AT24,E1:E24,7)"#, Want::Num(111.61345588628743)),
        ("B573", r#"=FORECAST.ETS(2,AT1:AT24,E1:E24,7)"#, Want::Num(108.95616559108052)),
        ("B574", r#"=FORECAST.ETS(8,AT1:AT24,E1:E24,7)"#, Want::Num(122.55562461978352)),
        ("B575", r#"=FORECAST.ETS.STAT(AU1:AU24,E1:E24,1,7)"#, Want::Num(0.251)),
        ("B576", r#"=FORECAST.ETS.STAT(AU1:AU24,E1:E24,2,7)"#, Want::Num(0.001)),
        ("B577", r#"=FORECAST.ETS.STAT(AU1:AU24,E1:E24,3,7)"#, Want::Num(0.001)),
        ("B578", r#"=FORECAST.ETS.STAT(AU1:AU24,E1:E24,4,7)"#, Want::Num(0.3575684198362671)),
        ("B579", r#"=FORECAST.ETS.STAT(AU1:AU24,E1:E24,5,7)"#, Want::Num(0.013223337780761945)),
        ("B580", r#"=FORECAST.ETS.STAT(AU1:AU24,E1:E24,6,7)"#, Want::Num(1.677481160459013)),
        ("B581", r#"=FORECAST.ETS.STAT(AU1:AU24,E1:E24,7,7)"#, Want::Num(2.0020973159303863)),
        ("B582", r#"=FORECAST.ETS.STAT(AU1:AU24,E1:E24,8,7)"#, Want::Num(1.0)),
        ("B583", r#"=FORECAST.ETS(24+1,AU1:AU24,E1:E24,7)"#, Want::Num(137.0616611093255)),
        ("B584", r#"=FORECAST.ETS(24+2,AU1:AU24,E1:E24,7)"#, Want::Num(133.91408378422145)),
        ("B585", r#"=FORECAST.ETS(24+7,AU1:AU24,E1:E24,7)"#, Want::Num(146.87138174889108)),
        ("B586", r#"=FORECAST.ETS(1,AU1:AU24,E1:E24,7)"#, Want::Num(106.6776817171482)),
        ("B587", r#"=FORECAST.ETS(2,AU1:AU24,E1:E24,7)"#, Want::Num(109.3383036618373)),
        ("B588", r#"=FORECAST.ETS(8,AU1:AU24,E1:E24,7)"#, Want::Num(116.63290245249806)),
        ("B589", r#"=FORECAST.ETS.STAT(AV1:AV24,E1:E24,1,7)"#, Want::Num(0.126)),
        ("B590", r#"=FORECAST.ETS.STAT(AV1:AV24,E1:E24,2,7)"#, Want::Num(0.001)),
        ("B591", r#"=FORECAST.ETS.STAT(AV1:AV24,E1:E24,3,7)"#, Want::Num(0.001)),
        ("B592", r#"=FORECAST.ETS.STAT(AV1:AV24,E1:E24,4,7)"#, Want::Num(0.3868049580122343)),
        ("B593", r#"=FORECAST.ETS.STAT(AV1:AV24,E1:E24,5,7)"#, Want::Num(0.017875126554675817)),
        ("B594", r#"=FORECAST.ETS.STAT(AV1:AV24,E1:E24,6,7)"#, Want::Num(2.338484631514106)),
        ("B595", r#"=FORECAST.ETS.STAT(AV1:AV24,E1:E24,7,7)"#, Want::Num(2.7129593246901202)),
        ("B596", r#"=FORECAST.ETS.STAT(AV1:AV24,E1:E24,8,7)"#, Want::Num(1.0)),
        ("B597", r#"=FORECAST.ETS(24+1,AV1:AV24,E1:E24,7)"#, Want::Num(136.3401486840357)),
        ("B598", r#"=FORECAST.ETS(24+2,AV1:AV24,E1:E24,7)"#, Want::Num(135.09268187085007)),
        ("B599", r#"=FORECAST.ETS(24+7,AV1:AV24,E1:E24,7)"#, Want::Num(147.59756379383265)),
        ("B600", r#"=FORECAST.ETS(1,AV1:AV24,E1:E24,7)"#, Want::Num(105.69224887527102)),
        ("B601", r#"=FORECAST.ETS(2,AV1:AV24,E1:E24,7)"#, Want::Num(110.34441670305503)),
        ("B602", r#"=FORECAST.ETS(8,AV1:AV24,E1:E24,7)"#, Want::Num(116.41805186339744)),
        ("B603", r#"=FORECAST.ETS.STAT(AW1:AW36,E1:E36,1,12)"#, Want::Num(0.251)),
        ("B604", r#"=FORECAST.ETS.STAT(AW1:AW36,E1:E36,2,12)"#, Want::Num(0.001)),
        ("B605", r#"=FORECAST.ETS.STAT(AW1:AW36,E1:E36,3,12)"#, Want::Num(0.001)),
        ("B606", r#"=FORECAST.ETS.STAT(AW1:AW36,E1:E36,4,12)"#, Want::Num(0.5409696821452489)),
        ("B607", r#"=FORECAST.ETS.STAT(AW1:AW36,E1:E36,5,12)"#, Want::Num(0.014832087802648925)),
        ("B608", r#"=FORECAST.ETS.STAT(AW1:AW36,E1:E36,6,12)"#, Want::Num(2.1101166463601797)),
        ("B609", r#"=FORECAST.ETS.STAT(AW1:AW36,E1:E36,7,12)"#, Want::Num(2.82041217208292)),
        ("B610", r#"=FORECAST.ETS.STAT(AW1:AW36,E1:E36,8,12)"#, Want::Num(1.0)),
        ("B611", r#"=FORECAST.ETS(36+1,AW1:AW36,E1:E36,12)"#, Want::Num(170.93329670628214)),
        ("B612", r#"=FORECAST.ETS(36+2,AW1:AW36,E1:E36,12)"#, Want::Num(166.0236744964041)),
        ("B613", r#"=FORECAST.ETS(36+12,AW1:AW36,E1:E36,12)"#, Want::Num(161.7405744009817)),
        ("B614", r#"=FORECAST.ETS(1,AW1:AW36,E1:E36,12)"#, Want::Num(117.24090180607377)),
        ("B615", r#"=FORECAST.ETS(2,AW1:AW36,E1:E36,12)"#, Want::Num(112.3312795961957)),
        ("B616", r#"=FORECAST.ETS(13,AW1:AW36,E1:E36,12)"#, Want::Num(135.1383667728099)),
        ("B617", r#"=FORECAST.ETS.STAT(AX1:AX36,E1:E36,1,12)"#, Want::Num(0.251)),
        ("B618", r#"=FORECAST.ETS.STAT(AX1:AX36,E1:E36,2,12)"#, Want::Num(0.001)),
        ("B619", r#"=FORECAST.ETS.STAT(AX1:AX36,E1:E36,3,12)"#, Want::Num(0.25)),
        ("B620", r#"=FORECAST.ETS.STAT(AX1:AX36,E1:E36,4,12)"#, Want::Num(0.5310825036771213)),
        ("B621", r#"=FORECAST.ETS.STAT(AX1:AX36,E1:E36,5,12)"#, Want::Num(0.010317724982916983)),
        ("B622", r#"=FORECAST.ETS.STAT(AX1:AX36,E1:E36,6,12)"#, Want::Num(1.47238830698027)),
        ("B623", r#"=FORECAST.ETS.STAT(AX1:AX36,E1:E36,7,12)"#, Want::Num(2.0704540137768026)),
        ("B624", r#"=FORECAST.ETS.STAT(AX1:AX36,E1:E36,8,12)"#, Want::Num(1.0)),
        ("B625", r#"=FORECAST.ETS(36+1,AX1:AX36,E1:E36,12)"#, Want::Num(165.38571201153837)),
        ("B626", r#"=FORECAST.ETS(36+2,AX1:AX36,E1:E36,12)"#, Want::Num(166.9268879606015)),
        ("B627", r#"=FORECAST.ETS(36+12,AX1:AX36,E1:E36,12)"#, Want::Num(164.989131147686)),
        ("B628", r#"=FORECAST.ETS(1,AX1:AX36,E1:E36,12)"#, Want::Num(112.88024715805565)),
        ("B629", r#"=FORECAST.ETS(2,AX1:AX36,E1:E36,12)"#, Want::Num(114.42142310711883)),
        ("B630", r#"=FORECAST.ETS(13,AX1:AX36,E1:E36,12)"#, Want::Num(130.38206877588323)),
        ("B631", r#"=FORECAST.ETS.STAT(AY1:AY36,E1:E36,1,12)"#, Want::Num(0.251)),
        ("B632", r#"=FORECAST.ETS.STAT(AY1:AY36,E1:E36,2,12)"#, Want::Num(0.001)),
        ("B633", r#"=FORECAST.ETS.STAT(AY1:AY36,E1:E36,3,12)"#, Want::Num(0.25)),
        ("B634", r#"=FORECAST.ETS.STAT(AY1:AY36,E1:E36,4,12)"#, Want::Num(0.6219616770694749)),
        ("B635", r#"=FORECAST.ETS.STAT(AY1:AY36,E1:E36,5,12)"#, Want::Num(0.022082306027432108)),
        ("B636", r#"=FORECAST.ETS.STAT(AY1:AY36,E1:E36,6,12)"#, Want::Num(3.161697759548597)),
        ("B637", r#"=FORECAST.ETS.STAT(AY1:AY36,E1:E36,7,12)"#, Want::Num(3.405323014751159)),
        ("B638", r#"=FORECAST.ETS.STAT(AY1:AY36,E1:E36,8,12)"#, Want::Num(1.0)),
        ("B639", r#"=FORECAST.ETS(36+1,AY1:AY36,E1:E36,12)"#, Want::Num(169.51406490850215)),
        ("B640", r#"=FORECAST.ETS(36+2,AY1:AY36,E1:E36,12)"#, Want::Num(164.02621785148418)),
        ("B641", r#"=FORECAST.ETS(36+12,AY1:AY36,E1:E36,12)"#, Want::Num(163.83675620220157)),
        ("B642", r#"=FORECAST.ETS(1,AY1:AY36,E1:E36,12)"#, Want::Num(115.16956597528547)),
        ("B643", r#"=FORECAST.ETS(2,AY1:AY36,E1:E36,12)"#, Want::Num(109.68171891826748)),
        ("B644", r#"=FORECAST.ETS(13,AY1:AY36,E1:E36,12)"#, Want::Num(133.28439895302435)),
        ("B645", r#"=FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,1,4)"#, Want::Num(0.126)),
        ("B646", r#"=FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,2,4)"#, Want::Num(0.001)),
        ("B647", r#"=FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,3,4)"#, Want::Num(0.001)),
        ("B648", r#"=FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,4,4)"#, Want::Num(0.11553611401459561)),
        ("B649", r#"=FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,5,4)"#, Want::Num(0.008315186093956295)),
        ("B650", r#"=FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,6,4)"#, Want::Num(0.8465000970666523)),
        ("B651", r#"=FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,7,4)"#, Want::Num(1.151874295409149)),
        ("B652", r#"=FORECAST.ETS.STAT(AZ1:AZ8,E1:E8,8,4)"#, Want::Num(1.0)),
        ("B653", r#"=FORECAST.ETS(8+1,AZ1:AZ8,E1:E8,4)"#, Want::Num(119.93603290161758)),
        ("B654", r#"=FORECAST.ETS(8+2,AZ1:AZ8,E1:E8,4)"#, Want::Num(115.92603341800682)),
        ("B655", r#"=FORECAST.ETS(8+4,AZ1:AZ8,E1:E8,4)"#, Want::Num(105.62455893697958)),
        ("B656", r#"=FORECAST.ETS(1,AZ1:AZ8,E1:E8,4)"#, Want::Num(108.78656176954402)),
        ("B657", r#"=FORECAST.ETS(2,AZ1:AZ8,E1:E8,4)"#, Want::Num(104.77656228593325)),
        ("B658", r#"=FORECAST.ETS(5,AZ1:AZ8,E1:E8,4)"#, Want::Num(114.36129733558082)),
        ("B659", r#"=FORECAST.ETS.STAT(BA1:BA9,E1:E9,1,4)"#, Want::Num(0.251)),
        ("B660", r#"=FORECAST.ETS.STAT(BA1:BA9,E1:E9,2,4)"#, Want::Num(0.001)),
        ("B661", r#"=FORECAST.ETS.STAT(BA1:BA9,E1:E9,3,4)"#, Want::Num(0.25)),
        ("B662", r#"=FORECAST.ETS.STAT(BA1:BA9,E1:E9,4,4)"#, Want::Num(0.12339110931030356)),
        ("B663", r#"=FORECAST.ETS.STAT(BA1:BA9,E1:E9,5,4)"#, Want::Num(0.011035881605753084)),
        ("B664", r#"=FORECAST.ETS.STAT(BA1:BA9,E1:E9,6,4)"#, Want::Num(1.1765496511624083)),
        ("B665", r#"=FORECAST.ETS.STAT(BA1:BA9,E1:E9,7,4)"#, Want::Num(1.594527292371589)),
        ("B666", r#"=FORECAST.ETS.STAT(BA1:BA9,E1:E9,8,4)"#, Want::Num(1.0)),
        ("B667", r#"=FORECAST.ETS(9+1,BA1:BA9,E1:E9,4)"#, Want::Num(116.8905808765124)),
        ("B668", r#"=FORECAST.ETS(9+2,BA1:BA9,E1:E9,4)"#, Want::Num(109.70210358026824)),
        ("B669", r#"=FORECAST.ETS(9+4,BA1:BA9,E1:E9,4)"#, Want::Num(127.57577908328767)),
        ("B670", r#"=FORECAST.ETS(1,BA1:BA9,E1:E9,4)"#, Want::Num(109.29755674345871)),
        ("B671", r#"=FORECAST.ETS(2,BA1:BA9,E1:E9,4)"#, Want::Num(104.70509931662644)),
        ("B672", r#"=FORECAST.ETS(5,BA1:BA9,E1:E9,4)"#, Want::Num(115.3902975234017)),
        ("B673", r#"=FORECAST.ETS.STAT(BB1:BB12,E1:E12,1,4)"#, Want::Num(0.002)),
        ("B674", r#"=FORECAST.ETS.STAT(BB1:BB12,E1:E12,2,4)"#, Want::Num(0.001)),
        ("B675", r#"=FORECAST.ETS.STAT(BB1:BB12,E1:E12,3,4)"#, Want::Num(0.5)),
        ("B676", r#"=FORECAST.ETS.STAT(BB1:BB12,E1:E12,4,4)"#, Want::Num(0.33086571947934984)),
        ("B677", r#"=FORECAST.ETS.STAT(BB1:BB12,E1:E12,5,4)"#, Want::Num(0.02142977604754624)),
        ("B678", r#"=FORECAST.ETS.STAT(BB1:BB12,E1:E12,6,4)"#, Want::Num(2.4241585935624883)),
        ("B679", r#"=FORECAST.ETS.STAT(BB1:BB12,E1:E12,7,4)"#, Want::Num(2.7675491037891966)),
        ("B680", r#"=FORECAST.ETS.STAT(BB1:BB12,E1:E12,8,4)"#, Want::Num(1.0)),
        ("B681", r#"=FORECAST.ETS(12+1,BB1:BB12,E1:E12,4)"#, Want::Num(127.65214990809159)),
        ("B682", r#"=FORECAST.ETS(12+2,BB1:BB12,E1:E12,4)"#, Want::Num(123.94600964630537)),
        ("B683", r#"=FORECAST.ETS(12+4,BB1:BB12,E1:E12,4)"#, Want::Num(111.2298460485194)),
        ("B684", r#"=FORECAST.ETS(1,BB1:BB12,E1:E12,4)"#, Want::Num(110.0278334192587)),
        ("B685", r#"=FORECAST.ETS(2,BB1:BB12,E1:E12,4)"#, Want::Num(106.32169315747247)),
        ("B686", r#"=FORECAST.ETS(5,BB1:BB12,E1:E12,4)"#, Want::Num(115.902605582203)),
        ("B687", r#"=FORECAST.ETS.STAT(BC1:BC13,E1:E13,1,4)"#, Want::Num(0.25)),
        ("B688", r#"=FORECAST.ETS.STAT(BC1:BC13,E1:E13,2,4)"#, Want::Num(0.001)),
        ("B689", r#"=FORECAST.ETS.STAT(BC1:BC13,E1:E13,3,4)"#, Want::Num(0.749)),
        ("B690", r#"=FORECAST.ETS.STAT(BC1:BC13,E1:E13,4,4)"#, Want::Num(0.3841405896332936)),
        ("B691", r#"=FORECAST.ETS.STAT(BC1:BC13,E1:E13,5,4)"#, Want::Num(0.024420129711236423)),
        ("B692", r#"=FORECAST.ETS.STAT(BC1:BC13,E1:E13,6,4)"#, Want::Num(2.814488345788962)),
        ("B693", r#"=FORECAST.ETS.STAT(BC1:BC13,E1:E13,7,4)"#, Want::Num(3.090158289552038)),
        ("B694", r#"=FORECAST.ETS.STAT(BC1:BC13,E1:E13,8,4)"#, Want::Num(1.0)),
        ("B695", r#"=FORECAST.ETS(13+1,BC1:BC13,E1:E13,4)"#, Want::Num(125.50526755342403)),
        ("B696", r#"=FORECAST.ETS(13+2,BC1:BC13,E1:E13,4)"#, Want::Num(112.65806416487192)),
        ("B697", r#"=FORECAST.ETS(13+4,BC1:BC13,E1:E13,4)"#, Want::Num(137.9704836676752)),
        ("B698", r#"=FORECAST.ETS(1,BC1:BC13,E1:E13,4)"#, Want::Num(112.61717506667522)),
        ("B699", r#"=FORECAST.ETS(2,BC1:BC13,E1:E13,4)"#, Want::Num(106.49028610267403)),
        ("B700", r#"=FORECAST.ETS(5,BC1:BC13,E1:E13,4)"#, Want::Num(118.95550221692521)),
        ("B701", r#"=FORECAST.ETS.STAT(BD1:BD16,E1:E16,1,4)"#, Want::Num(0.002)),
        ("B702", r#"=FORECAST.ETS.STAT(BD1:BD16,E1:E16,2,4)"#, Want::Num(0.001)),
        ("B703", r#"=FORECAST.ETS.STAT(BD1:BD16,E1:E16,3,4)"#, Want::Num(0.125)),
        ("B704", r#"=FORECAST.ETS.STAT(BD1:BD16,E1:E16,4,4)"#, Want::Num(0.25379384611135836)),
        ("B705", r#"=FORECAST.ETS.STAT(BD1:BD16,E1:E16,5,4)"#, Want::Num(0.019316101480713752)),
        ("B706", r#"=FORECAST.ETS.STAT(BD1:BD16,E1:E16,6,4)"#, Want::Num(2.250587428683057)),
        ("B707", r#"=FORECAST.ETS.STAT(BD1:BD16,E1:E16,7,4)"#, Want::Num(2.740653672482709)),
        ("B708", r#"=FORECAST.ETS.STAT(BD1:BD16,E1:E16,8,4)"#, Want::Num(1.0)),
        ("B709", r#"=FORECAST.ETS(16+1,BD1:BD16,E1:E16,4)"#, Want::Num(135.09889076712102)),
        ("B710", r#"=FORECAST.ETS(16+2,BD1:BD16,E1:E16,4)"#, Want::Num(130.54026574950416)),
        ("B711", r#"=FORECAST.ETS(16+4,BD1:BD16,E1:E16,4)"#, Want::Num(118.10739526575526)),
        ("B712", r#"=FORECAST.ETS(1,BD1:BD16,E1:E16,4)"#, Want::Num(109.73926622870206)),
        ("B713", r#"=FORECAST.ETS(2,BD1:BD16,E1:E16,4)"#, Want::Num(105.18064121108523)),
        ("B714", r#"=FORECAST.ETS(5,BD1:BD16,E1:E16,4)"#, Want::Num(116.07917236330681)),
        ("B715", r#"=FORECAST.ETS.STAT(BE1:BE20,E1:E20,1,4)"#, Want::Num(0.126)),
        ("B716", r#"=FORECAST.ETS.STAT(BE1:BE20,E1:E20,2,4)"#, Want::Num(0.001)),
        ("B717", r#"=FORECAST.ETS.STAT(BE1:BE20,E1:E20,3,4)"#, Want::Num(0.001)),
        ("B718", r#"=FORECAST.ETS.STAT(BE1:BE20,E1:E20,4,4)"#, Want::Num(0.31232180229556195)),
        ("B719", r#"=FORECAST.ETS.STAT(BE1:BE20,E1:E20,5,4)"#, Want::Num(0.021286753631498075)),
        ("B720", r#"=FORECAST.ETS.STAT(BE1:BE20,E1:E20,6,4)"#, Want::Num(2.679209991655801)),
        ("B721", r#"=FORECAST.ETS.STAT(BE1:BE20,E1:E20,7,4)"#, Want::Num(3.315473016380455)),
        ("B722", r#"=FORECAST.ETS.STAT(BE1:BE20,E1:E20,8,4)"#, Want::Num(1.0)),
        ("B723", r#"=FORECAST.ETS(20+1,BE1:BE20,E1:E20,4)"#, Want::Num(142.72283313720905)),
        ("B724", r#"=FORECAST.ETS(20+2,BE1:BE20,E1:E20,4)"#, Want::Num(137.72327804833094)),
        ("B725", r#"=FORECAST.ETS(20+4,BE1:BE20,E1:E20,4)"#, Want::Num(125.41043791189469)),
        ("B726", r#"=FORECAST.ETS(1,BE1:BE20,E1:E20,4)"#, Want::Num(109.84079692786713)),
        ("B727", r#"=FORECAST.ETS(2,BE1:BE20,E1:E20,4)"#, Want::Num(104.84124183898906)),
        ("B728", r#"=FORECAST.ETS(5,BE1:BE20,E1:E20,4)"#, Want::Num(116.41720416973551)),
        ("B729", r#"=FORECAST.ETS.STAT(BF1:BF24,E1:E24,1,4)"#, Want::Num(0.126)),
        ("B730", r#"=FORECAST.ETS.STAT(BF1:BF24,E1:E24,2,4)"#, Want::Num(0.001)),
        ("B731", r#"=FORECAST.ETS.STAT(BF1:BF24,E1:E24,3,4)"#, Want::Num(0.001)),
        ("B732", r#"=FORECAST.ETS.STAT(BF1:BF24,E1:E24,4,4)"#, Want::Num(0.21113640927614574)),
        ("B733", r#"=FORECAST.ETS.STAT(BF1:BF24,E1:E24,5,4)"#, Want::Num(0.016407335152997794)),
        ("B734", r#"=FORECAST.ETS.STAT(BF1:BF24,E1:E24,6,4)"#, Want::Num(2.094955777526282)),
        ("B735", r#"=FORECAST.ETS.STAT(BF1:BF24,E1:E24,7,4)"#, Want::Num(2.9867783479319168)),
        ("B736", r#"=FORECAST.ETS.STAT(BF1:BF24,E1:E24,8,4)"#, Want::Num(1.0)),
        ("B737", r#"=FORECAST.ETS(24+1,BF1:BF24,E1:E24,4)"#, Want::Num(149.75526663749903)),
        ("B738", r#"=FORECAST.ETS(24+2,BF1:BF24,E1:E24,4)"#, Want::Num(144.77799817156608)),
        ("B739", r#"=FORECAST.ETS(24+4,BF1:BF24,E1:E24,4)"#, Want::Num(132.51359834426202)),
        ("B740", r#"=FORECAST.ETS(1,BF1:BF24,E1:E24,4)"#, Want::Num(109.73221293861113)),
        ("B741", r#"=FORECAST.ETS(2,BF1:BF24,E1:E24,4)"#, Want::Num(104.75494447267819)),
        ("B742", r#"=FORECAST.ETS(5,BF1:BF24,E1:E24,4)"#, Want::Num(116.40272188842579)),
        ("B743", r#"=FORECAST.ETS.STAT(BG1:BG32,E1:E32,1,4)"#, Want::Num(0.002)),
        ("B744", r#"=FORECAST.ETS.STAT(BG1:BG32,E1:E32,2,4)"#, Want::Num(0.001)),
        ("B745", r#"=FORECAST.ETS.STAT(BG1:BG32,E1:E32,3,4)"#, Want::Num(0.125)),
        ("B746", r#"=FORECAST.ETS.STAT(BG1:BG32,E1:E32,4,4)"#, Want::Num(0.22141849039692488)),
        ("B747", r#"=FORECAST.ETS.STAT(BG1:BG32,E1:E32,5,4)"#, Want::Num(0.016394600447094326)),
        ("B748", r#"=FORECAST.ETS.STAT(BG1:BG32,E1:E32,6,4)"#, Want::Num(2.2850177334209887)),
        ("B749", r#"=FORECAST.ETS.STAT(BG1:BG32,E1:E32,7,4)"#, Want::Num(2.8830219009284335)),
        ("B750", r#"=FORECAST.ETS.STAT(BG1:BG32,E1:E32,8,4)"#, Want::Num(1.0)),
        ("B751", r#"=FORECAST.ETS(32+1,BG1:BG32,E1:E32,4)"#, Want::Num(160.86371493206838)),
        ("B752", r#"=FORECAST.ETS(32+2,BG1:BG32,E1:E32,4)"#, Want::Num(154.45035108527276)),
        ("B753", r#"=FORECAST.ETS(32+4,BG1:BG32,E1:E32,4)"#, Want::Num(144.88210366874173)),
        ("B754", r#"=FORECAST.ETS(1,BG1:BG32,E1:E32,4)"#, Want::Num(109.72875757342194)),
        ("B755", r#"=FORECAST.ETS(2,BG1:BG32,E1:E32,4)"#, Want::Num(103.31539372662635)),
        ("B756", r#"=FORECAST.ETS(5,BG1:BG32,E1:E32,4)"#, Want::Num(116.12062724325276)),
    ];
    let mut wb = book();
    for (cell, f, _) in rows {
        set(&mut wb, cell, Cell::formula(Formula::new(f)));
    }
    Calc::new().recalc_all(&mut wb);
    let mut bad = Vec::new();
    for (cell, f, want) in rows {
        let got = wb.sheet(0).unwrap().value(CellRef::parse(cell).unwrap());
        let ok = match (want, &got) {
            (Want::Num(w), Value::Number(g)) => (w - g).abs() <= 1e-6 * w.abs().max(1e-3) || w == g,
            (Want::Text(w), Value::Text(g)) => &**g == *w,
            (Want::Bool(w), Value::Bool(g)) => w == g,
            (Want::Err(w), Value::Error(e)) => CellError::parse(w) == Some(*e),
            _ => false,
        };
        if !ok {
            bad.push(format!("{cell} {f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
