"""Check Rev.C power paths that ERC cannot infer from passive pins."""

import sys
import xml.etree.ElementTree as ET


def check(netlist):
    nets = {
        net.get("name").removeprefix("/"): {
            f"{pin.get('ref')}.{pin.get('pin')}" for pin in net
        }
        for net in netlist.findall("nets/net")
    }
    # Raw pack voltage stays off board. Servo +5 V terminates at J13.
    paths = {
        "3V3": "C10.1 C11.1 C14.1 C4.1 C5.1 C6.1 C7.1 C8.1 C9.1 J1.1 J1.2 J10.1 J11.1 J3.1 J4.1 J5.5 J6.4 J9.1 R3.1 TP2.1 U3.1 U3.8",
        "AMP_BCLK": "J1.6 R17.1 U3.4",
        "AMP_BCLK_5": "J7.6 U3.11",
        "AMP_DIN": "J1.12 R16.1 U3.3",
        "AMP_DIN_5": "J7.5 U3.12",
        "AMP_LRC": "J1.7 R18.1 U3.5",
        "AMP_LRC_5": "J7.7 U3.10",
        "AMP_SD": "J7.3 R12.2 R9.1",
        "AMP_SD_IO": "J2.17 R15.1 U3.2",
        "AMP_VDD": "C1.1 C15.1 C2.1 J7.1 JP2.2 U3.14",
        "ESP_VIN": "J1.21 JP1.2",
        "EXP_GPIO2": "J11.3 J2.5",
        "EXP_GPIO21": "J11.4 J2.18",
        "EXP_GPIO39": "J11.5 J2.9",
        "EXP_GPIO40": "J11.6 J2.8",
        "GND": "C1.2 C10.2 C11.2 C14.2 C15.2 C2.2 C4.2 C5.2 C6.2 C7.2 C8.2 C9.2 J1.22 J10.2 J11.2 J12.1 J13.1 J15.1 J2.1 J2.21 J2.22 J3.5 J3.6 J4.2 J4.7 J5.1 J6.5 J6.6 J7.2 J8.1 J9.2 J7.4 R15.2 R16.2 R17.2 R18.2 R8.2 R9.2 TP1.1 U2.2 U2.3 U2.5 U3.7",
        "IMU_INT": "J1.16 J4.8",
        "PACK_2S": "J15.2 SW1.1",
        "PACK_SW": "SW1.3 U2.1",
        "SERVO_5V": "J12.2 J13.2 U2.4",
        "UBEC_5V": "J8.2 JP1.1 JP2.1 TP3.1 U2.6",
        "MIC_SCK": "J1.8 J6.1",
        "MIC_SD": "J1.10 J6.2 R8.1",
        "MIC_WS": "J1.9 J6.3",
        "PCA_OE": "J1.11 J5.2 R3.2",
        "RADAR_A_OUT": "J1.17 J9.3",
        "RADAR_B_OUT": "J1.20 J10.3",
        "RADAR_B_SCL": "J1.18 J10.4",
        "RADAR_B_SDA": "J1.19 J10.5",
        "SCL": "J1.4 J3.3 J4.3 J5.3 J9.4",
        "SDA": "J1.5 J3.4 J4.4 J5.4 J9.5",
        "SD_BUF": "R12.1 U3.13",
        "TOUCH_IRQ": "J1.15 J3.2",
    }
    paths.update({f"ELE{i}": f"J3.{i+7} J{17+i//6}.{i%6+1}" for i in range(12)})
    paths.update(SPK_P="J19.1 J20.1", SPK_N="J19.2 J20.2")
    for name, pins in paths.items():
        expected = set(pins.split())
        actual = nets.get(name, set())
        if missing := expected - actual:
            yield f"{name} missing {sorted(missing)}"
        if extra := actual - expected:
            yield f"{name} unexpectedly connected to {sorted(extra)}"

    if not any(
        name.startswith("unconnected-") and pins == {"J5.6"}
        for name, pins in nets.items()
    ):
        yield "J5.6 must stay NC. Use J13 rear lands for servo power."

    for name in nets.keys() - paths.keys():
        if not name.startswith("unconnected-"):
            yield f"unexpected net {name}"
        elif len(nets[name]) != 1:
            yield f"{name} must be an isolated no-connect"

    components = {c.get("ref"): c for c in netlist.findall("components/comp")}
    if "U1" in components or {r for r in components if r.startswith("TP")} != {"TP1", "TP2", "TP3"}:
        yield "expected one UBEC (U2) and power test points TP1, TP2, TP3"
    if not any(n.startswith("unconnected-") and pins == {"J2.4"} for n, pins in nets.items()):
        yield "GPIO1 must stay NC on the 5 V carrier"
    external = {r for r, c in components.items() if c.find("property[@name='exclude_from_board']") is not None}
    if external != {"J12", "J15", "J19", "SW1", "U2"}:
        yield f"expected only speaker and PCA terminals, pack, switch and UBEC off board, got {sorted(external)}"
    if "SW1" not in components or components["SW1"].findtext("fields/field[@name='MPN']") != "S1A":
        yield "SW1 must be the external NKK S1A switch (lugs 1 and 3)"
    if "J8" not in components or not components["J8"].findtext("value", "").startswith("S2B-XH-A"):
        yield "J8 must be the right-angle XH 5 V inlet"
    if components["J20"].findtext("fields/field[@name='MPN']") != "S2B-PH-K":
        yield "J20 must be JST S2B-PH-K"
    for ref, comp in components.items():
        if not ref.startswith("TP") and not comp.findtext("fields/field[@name='MPN']"):
            yield f"{ref} missing MPN or explicit TBD"
    dnp = {r for r, c in components.items() if c.find("property[@name='dnp']") is not None}
    if dnp:
        yield f"review default population: {sorted(dnp)}"
    if {r for r in components if r.startswith("R") and r[1:].isdigit()} & {"R4", "R5", "R6", "R7"}:
        yield "carrier I2C pull-ups R4-R7 must stay off the board"
    for ref, value in {
        "R12": "2k2", "R15": "10k",
        "R3": "2k2", "R9": "10k",
        "R8": "100k", "R16": "47k", "R17": "47k", "R18": "47k",
        **{f"C{i}": "100n" for i in (1, 4, 6, 7, 8, 9, 10, 11, 14, 15)},
        "C2": "10u", "C5": "10u",
        "U3": "TXU0104PW",
    }.items():
        if ref not in components or components[ref].findtext("value").split()[0] != value:
            yield f"{ref} expected {value}"

    expected_footprints = {
        "J17": "Connector_PinHeader_2.00mm:PinHeader_1x06_P2.00mm_Vertical",
        "J18": "Connector_PinHeader_2.00mm:PinHeader_1x06_P2.00mm_Vertical",
        "J20": "YB_Carrier_A:PH_2P_LongPad",
        "J13": "YB_Carrier_A:XH_2P_LongPad",
        "J8": "Connector_JST:JST_XH_S2B-XH-A_1x02_P2.50mm_Horizontal",
        "J3": "YB_Carrier_A:MPR121_20x30",
        "J4": "Connector_PinSocket_2.54mm:PinSocket_1x08_P2.54mm_Vertical",
        "J5": "Connector_PinSocket_2.54mm:PinSocket_1x06_P2.54mm_Vertical",
        "J6": "YB_Carrier_A:PinSocket_2x03_P2.54mm_P8.00mm_Vertical",
        "J7": "Connector_PinSocket_2.54mm:PinSocket_1x07_P2.54mm_Vertical",
        "J9": "Connector_PinHeader_2.54mm:PinHeader_1x05_P2.54mm_Vertical",
        "J10": "Connector_PinHeader_2.54mm:PinHeader_1x05_P2.54mm_Vertical",
        "JP1": "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical",
        "JP2": "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical",
        "U3": "Package_SO:TSSOP-14_4.4x5mm_P0.65mm",
        "H1": "MountingHole:MountingHole_2.5mm",
        "H2": "MountingHole:MountingHole_2.5mm",
        "H3": "MountingHole:MountingHole_2.5mm",
        **{f"H{i}": "MountingHole:MountingHole_2.5mm" for i in range(4, 9)},
    }
    for ref, footprint in expected_footprints.items():
        if ref not in components or components[ref].findtext("footprint") != footprint:
            yield f"{ref} expected {footprint}"


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("Usage: python3 check_power.py YB_Carrier_A.xml")
    errors = list(check(ET.parse(sys.argv[1])))
    if errors:
        sys.exit("\n".join(errors))
    print("Rev.C power, isolation, module pins and population OK")
