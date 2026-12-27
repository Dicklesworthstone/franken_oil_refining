"""The official MCP library as the client of refinery_mcp.py. usage: official.py MODE SERVER GAME ARGUMENTS..."""
import asyncio, importlib.metadata, sys
from mcp import Client, MCPError, StdioServerParameters

async def main(mode, server, *game):
    what = StdioServerParameters(command="/opt/homebrew/bin/python3", args=["-I", "-B", server, *game])
    async with Client(what, mode=mode) as client:
        print(f"mcp {importlib.metadata.version('mcp')}, mode {mode}: speaks {client.protocol_version}, server {client.server_info}")
        print("  instructions:", (client.instructions or "")[:60])
        tools = (await client.list_tools()).tools
        print("  tools:", [tool.name for tool in tools])
        begun = (await client.call_tool("refinery_begin", {"number": 5, "days": 2})).structured_content
        month = begun["month"]
        tried = await client.call_tool("refinery_try", {"month": month, "settings": ["1100/1000/1000", "800/1000/1000"]})
        print("  try:", tried.is_error, [("refused" in hour) for hour in tried.structured_content["hours"]])
        wrong = await client.call_tool("refinery_day", {"month": month, "day": 0, "sell": {"petrol": 1}})
        print("  wrong:", wrong.is_error, wrong.content[0].text[:110])
        told = await client.call_tool("refinery_day", {"month": month, "day": 0, "run": "1100/1000/1000", "sell": {"diesel": 100}})
        print("  day:", told.is_error, told.structured_content["morning"]["day"], told.structured_content["sold_tons"])
        told = await client.call_tool("refinery_day", {"month": month, "day": 1})
        print("  over:", told.structured_content["over"], told.structured_content["you"]["world"][:16])
        try:
            print("  unknown tool:", await client.call_tool("drop_tables", {}))
        except MCPError as error:
            print("  unknown tool:", error)
asyncio.run(main(*sys.argv[1:]))
