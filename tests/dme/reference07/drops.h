/* DME loot schema v1. Only bounded data, no plugin code or script evaluation. */
#pragma once
#include "random.h"
#include <stdio.h>
#include <wchar.h>

enum { MAX_GROUPS=8, MAX_OPTIONS=32, MAX_RULES=16 };
typedef struct { uint32_t stat, effect; } Option;
typedef struct { unsigned count; Option options[MAX_OPTIONS]; } Group;
typedef struct { char id[64]; unsigned count; Group groups[MAX_GROUPS]; } Rule;

static int word(const char *s) {
    return *s && strlen(s)<64 &&
        strspn(s,"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-")==strlen(s);
}
static int parse_group(char *line, Group *g) {
    g->count=0;
    while (line) {
        char *next=strchr(line,',');
        if (next) *next++=0;
        char *buff=strchr(line,':');
        if (!buff || g->count==MAX_OPTIONS) return 0;
        *buff++=0;
        if (!word(line) || !word(buff)) return 0;
        Option opt={dme_id(line),dme_id(buff)};
        if (!opt.stat || !opt.effect) return 0;
        g->options[g->count++]=opt;
        line=next;
    }
    return g->count>0;
}
static DWORD read_ascii(const wchar_t *path,const wchar_t *section,const wchar_t *key,char *out,DWORD cap) {
    wchar_t value[4096];
    DWORD n=GetPrivateProfileStringW(section,key,L"",value,cap,path);
    for (DWORD i=0;i<n;i++) {
        if (value[i]>127) { out[0]=0; return 0; }
        out[i]=(char)value[i];
    }
    out[n]=0;
    return n;
}
#include "affix_table.h"
static int load_rule(const wchar_t *path, const char *title, Rule *out) {
    WIN32_FILE_ATTRIBUTE_DATA info;
    if (!GetFileAttributesExW(path,GetFileExInfoStandard,&info) ||
        info.dwFileAttributes&(FILE_ATTRIBUTE_DIRECTORY|FILE_ATTRIBUTE_REPARSE_POINT) ||
        info.nFileSizeHigh || info.nFileSizeLow>32768) return 0;
    char line[4096];
    #define READ(section,key) read_ascii(path,L##section,L##key,line,sizeof line)
    READ("DME","version");
    int v3=!strcmp(line,"3")||!strcmp(line,"4");
    if (!v3 && strcmp(line,"1")) return 0;
    READ("DME","title");
    if (!*line || (title && strcmp(title,line))) return 0;
    READ("loot","type");
    if (strcmp(line,"trinket")) return 0;
    READ("loot","id");
    if (strcmp(line,"*") && !word(line)) return 0;
    strcpy_s(out->id,sizeof out->id,line);
    if(v3) {
        if(rt_active || !rt_load(path))return 0;
        out->count=0;
        return 1;
    }
    if (READ("loot","groups")!=1 || *line<'1' || *line>'0'+MAX_GROUPS) return 0;
    out->count=(unsigned)(*line-'0');
    for (unsigned i=0;i<out->count;i++) {
        wchar_t key[]=L"group1";
        key[5]+=(char)i;
        if (read_ascii(path,L"loot",key,line,sizeof line)>=sizeof line-1 || !parse_group(line,&out->groups[i])) return 0;
    }
    #undef READ
    return 1;
}
static int roll_drop(const Rule *rule, uint64_t *state, uint32_t *out) {
    Option chosen[MAX_GROUPS];
    for (unsigned i=0;i<rule->count;i++) {
        const Group *group=&rule->groups[i];
        unsigned n=0;
        Option choices[MAX_OPTIONS];
        for (unsigned k=0;k<group->count;k++) {
            Option o=group->options[k];
            unsigned j=0;
            while (j<i && chosen[j].stat!=o.stat && chosen[j].effect!=o.effect) j++;
            if (j==i) choices[n++]=o;
        }
        if (!n) return 0;
        chosen[i]=choices[dme_index(state,n)];
        out[i]=chosen[i].effect;
    }
    return 1;
}
