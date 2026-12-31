# What is Alfred?
Alfred is a free framework able to manage multi-channel user interactions with AI and other services.
The main idea behind Alfred is to allow users to add features easily, like installing applications on a device.

The core of the framwork is written in Rust, but each applications (named "modules") can be written in different languages.

Each module does a specific job: there is a module which receives and sends messages using Telegram, there is a module which interact with OpenAI, another module interacts with HomeAssistant and so on. The modules exchange messages using a PUB/SUB architecture (implemented with an [MQTT](https://mqtt.org/) 5 broker such as [Mosquitto](https://mosquitto.org/)). This system allows to be technology-independent: for example, you can use the SpeechToText by OpenAI or choosing the one from Google, running the proper module without changing anything.

# Core Structure

## Library
### message
### module

## Broker
There is no daemon anymore: the modules connect to an MQTT 5 broker. See [broker.md](broker.md) for the setup and [protocol.md](protocol.md) for the message format.

## Cleaner
Deletes the old temporary files of the modules (e.g. audio files) from `tmp_dir`, checking every 5 minutes. To run it, add
`"cleaner"` to `modules`; it does not need the broker.

```toml
[cleaner]
max_age_minutes = "60"     # default: 60
extensions = "wav,mp3"     # default: wav,mp3
```

`tmp_dir` can be shared with other programs, so only the files named `<uuid v4>.<extension>` are deleted: a module that
wants its temporary files to be cleaned has to follow this convention. Subdirectories and symbolic links are ignored.

## Cron
## Downloader
## Logs
## Routing
## Runner

## Config files
### config.toml
### cron.toml
### repositories.toml
### routing.toml
