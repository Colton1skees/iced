from pathlib import Path
import idc
BASE_ADDR = 0x140000000
print("hello")
sb = ""
count = 0
file_path = "C:\\Users\\colton\\source\\repos\\iced\\src\\rust\\iced-x86\\src\\ida_table_gen_output.txt"
print(Path(file_path).is_file())
with open(file_path, "r") as f:
    lines = f.readlines()
    for line in lines:
        if "-----------------------------------" in line:
            sb += f"tbl{count} = ["
            count += 1
            continue
        if "Decode fn address:" not in line:
            continue
        address = int(line.split("Decode fn address: ")[1].split(",")[0], 16) + BASE_ADDR
        has_modrm = line.split("has_modrm: ")[1].strip() == "true"
        name = idc.get_func_name(address)
        #name = name.split("::decode")[0]
        name = name.split("::")[-2]
        #ame = name.split("::")[-1]
        print(name)
        #print(f"Address: {hex(address)}, has_modrm: {has_modrm}")

    