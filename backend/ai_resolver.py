from ollama import Client

def resolve_client():
    client = Client(
        host='http://192.168.86.133:11390'
    )
    return client