<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>POST Create Activity</name>
   <tag></tag>
   <elementGuidId>eeac0d1e-74a9-4d10-932e-4b49b6cdcfcf</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>true</autoUpdateContent>
   <connectionTimeout>0</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;id\&quot;: ${activityId},\n  \&quot;title\&quot;: \&quot;${activityTitle}\&quot;,\n  \&quot;dueDate\&quot;: \&quot;${dueDate}\&quot;,\n  \&quot;completed\&quot;: ${completed}\n}&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>76d9a96b-e76e-4d06-b61d-80ff4491735c</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.4.3</katalonVersion>
   <maxResponseSize>0</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>${GlobalVariable.baseUrl}/Activities</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>0</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>&#x27;101&#x27;</defaultValue>
      <description></description>
      <id>0c746b40-dd5d-4015-9e69-a6294f8e2d48</id>
      <masked>false</masked>
      <name>activityId</name>
   </variables>
   <variables>
      <defaultValue>&#x27;Activity Created by Katalon&#x27;</defaultValue>
      <description></description>
      <id>f2c429fe-f212-4159-9def-aa3bd61c93f6</id>
      <masked>false</masked>
      <name>activityTitle</name>
   </variables>
   <variables>
      <defaultValue>&#x27;2026-04-30T00:00:00.000Z&#x27;</defaultValue>
      <description></description>
      <id>5cca97ed-2de6-4ab2-a1b7-2586feefa9f5</id>
      <masked>false</masked>
      <name>dueDate</name>
   </variables>
   <variables>
      <defaultValue>&#x27;false&#x27;</defaultValue>
      <description></description>
      <id>5339e96b-1587-4bdd-8163-77ba360da07c</id>
      <masked>false</masked>
      <name>completed</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()
ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()

WS.verifyResponseStatusCode(response, 200)
WS.verifyElementPropertyValue(response, &#x27;id&#x27;, 101)
WS.verifyElementPropertyValue(response, &#x27;title&#x27;, &#x27;Activity Created by Katalon&#x27;)
WS.verifyElementPropertyValue(response, &#x27;completed&#x27;, false)
</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
